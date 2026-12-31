// slint-compose's generated support code keeps generator names and one-line layout; detekt has no per-file
// config, so this file is suppressed as recorded in doc/troubleshooting/detekt-rejects-slint-compose-generated-kotlin.md.
@file:Suppress("ALL")
package screens.support

import androidx.compose.runtime.*

/** Where an element's geometry and accessibility are described: a component, and the element's number in it. */
class At(val owner: Sub, val index: Int)
sealed class Tree { internal var home: Node? = null }
/** One element of the generated tree. [at] runs from the component that declares it to the one that places it. */
class Node(val item: Item, vararg val at: At) : Tree() {
    var children: Array<out Tree> = emptyArray(); private set
    init { item.node = this }
    operator fun invoke(vararg c: Tree): Node { children = c; for (x in c) x.home = this; return this }
    /** The `for` or `if` this element was made by, when it is the first element of one. */
    internal var madeBy: Rep<*, *>? = null
    internal val around: Node? get() = home ?: madeBy?.home
    val place: At get() = at.last()
    val acc: Acc? by lazy { at.reversed().mapNotNull { it.owner.acc(it.index) }.reduceOrNull { a, b -> a.over(b) } }
}

/** Base of every generated component. */
abstract class Sub {
    open fun w(i: Int): Float = 0f
    open fun h(i: Int): Float = 0f
    open fun x(i: Int): Float = 0f
    open fun y(i: Int): Float = 0f
    open fun acc(i: Int): Acc? = null
    open fun layoutInfo(horizontal: Boolean): LayoutInfo = LayoutInfo()
    open fun heightInfoAt(width: Float): LayoutInfo = layoutInfo(false)
    fun itemInfo(horizontal: Boolean, width: Float = -1f) = LayoutItemInfo(if (!horizontal && width >= 0f) heightInfoAt(width) else layoutInfo(horizontal))
    /** This element, or the cells of this Row, as cells of the GridLayout around it. */
    open fun gridInput(new_row: Boolean): List<GridLayoutInputData> = listOf(GridLayoutInputData(new_row = new_row))
    open fun gridInfo(horizontal: Boolean, i: Int): LayoutInfo = LayoutInfo()
    open fun start(r: Running) {}
    open val tree: Node get() = error("this component is only used inside others")
}
abstract class GlobalBase { open fun start(r: Running) {} }

/** The elements of a `for` or an `if`. They are kept while the model grows, shrinks or changes, as Slint keeps them. */
class Rep<M, C : Sub>(private val model: () -> List<M>, private val make: (Int, ModelRef<M>) -> C) : Tree() {
    private val kept = ArrayList<C>()
    private val ref = ModelRef(model)
    @Suppress("LeakingThis") val instances: List<C> by derivedStateOf {
        val n = model().size
        while (kept.size > n) kept.removeAt(kept.size - 1)
        while (kept.size < n) kept += make(kept.size, ref).also { c -> c.tree.madeBy = this; placeRow?.invoke(kept.size, c) }
        kept.toList()
    }
    val size: Int get() = instances.size
    /** Slint's ListView: rows are stacked below each other and the content is as tall as all of them. */
    fun listView(contentY: Prop<Float>, contentHeight: Prop<Float>?, contentWidth: Prop<Float>?, height: Prop<Float>, width: Prop<Float>, y: (C) -> Prop<Float>, h: (C) -> Float): Rep<M, C> {
        contentHeight?.bind { var s = 0f; for (c in instances) s += h(c); s }
        contentWidth?.bind { width.value }
        placeRow = { i, c -> y(c).bind { var s = 0f; for (k in 0 until i) s += h(kept[k]); s } }
        return this
    }
    internal var placeRow: ((Int, C) -> Unit)? = null
    companion object { fun <C : Sub> on(show: () -> Boolean, make: () -> C) = Rep<Unit, C>({ if (show()) ONE else NONE }) { _, _ -> make() } ; private val ONE = listOf(Unit); private val NONE = emptyList<Unit>() }
}
class ModelRef<M>(val get: () -> List<M>) { inline fun at(i: Int, default: () -> M): M = get().at(i, default) }
inline fun <T> List<T>.at(i: Int, default: () -> T): T = if (i in indices) this[i] else default()
/** `for i in 5`: a model of five numbers. */
fun intModel(n: Int): List<Int> = object : AbstractList<Int>() { override val size = n.coerceAtLeast(0); override fun get(index: Int) = index }

class Popup<C : Sub>(val create: () -> C, val isTooltip: Boolean, val position: (C) -> LogicalPosition) {
    internal var shown: Shown? = null
    class Shown(val root: Sub, val policy: E_PopupClosePolicy, val anchor: Item, val position: () -> LogicalPosition, val isTooltip: Boolean, val close: () -> Unit)
    fun show(ctx: SlintContext, policy: E_PopupClosePolicy, anchor: Item) {
        close(ctx); val c = create()
        shown = Shown(c, policy, anchor, { position(c) }, isTooltip) { close(ctx) }.also { ctx.popups += it }
    }
    fun close(ctx: SlintContext) { shown?.let { ctx.popups -= it }; shown = null }
}

/** What an element tells assistive technology. Everything is a function because Slint's accessible properties are bindings too. */
class Acc(
    val role: (() -> E_AccessibleRole)? = null, val label: (() -> Any)? = null, val description: (() -> Any)? = null, val value: (() -> Any)? = null,
    val valueMinimum: (() -> Any)? = null, val valueMaximum: (() -> Any)? = null, val valueStep: (() -> Any)? = null, val checkable: (() -> Any)? = null, val checked: (() -> Any)? = null,
    val delegateFocus: (() -> Any)? = null, val enabled: (() -> Any)? = null, val expandable: (() -> Any)? = null, val expanded: (() -> Any)? = null, val itemCount: (() -> Any)? = null, val itemIndex: (() -> Any)? = null,
    val itemSelectable: (() -> Any)? = null, val itemSelected: (() -> Any)? = null, val liveRegion: (() -> Any)? = null, val orientation: (() -> Any)? = null, val readOnly: (() -> Any)? = null, val placeholderText: (() -> Any)? = null, val id: (() -> Any)? = null,
    val actionDefault: (() -> Unit)? = null, val actionIncrement: (() -> Unit)? = null, val actionDecrement: (() -> Unit)? = null, val actionExpand: (() -> Unit)? = null, val actionSetValue: ((String) -> Unit)? = null, val actionSetSelectionOffsets: ((Int, Int) -> Unit)? = null,
) {
    /** An outer component's description wins over the inner one's, property by property. */
    fun over(o: Acc) = Acc(role ?: o.role, label ?: o.label, description ?: o.description, value ?: o.value, valueMinimum ?: o.valueMinimum, valueMaximum ?: o.valueMaximum, valueStep ?: o.valueStep, checkable ?: o.checkable, checked ?: o.checked,
        delegateFocus ?: o.delegateFocus, enabled ?: o.enabled, expandable ?: o.expandable, expanded ?: o.expanded, itemCount ?: o.itemCount, itemIndex ?: o.itemIndex, itemSelectable ?: o.itemSelectable, itemSelected ?: o.itemSelected, liveRegion ?: o.liveRegion,
        orientation ?: o.orientation, readOnly ?: o.readOnly, placeholderText ?: o.placeholderText, id ?: o.id, actionDefault ?: o.actionDefault, actionIncrement ?: o.actionIncrement, actionDecrement ?: o.actionDecrement, actionExpand ?: o.actionExpand, actionSetValue ?: o.actionSetValue, actionSetSelectionOffsets ?: o.actionSetSelectionOffsets)
}
