// slint-compose's generated support code keeps generator names and one-line layout; detekt has no per-file
// config, so this file is suppressed as recorded in doc/troubleshooting/detekt-rejects-slint-compose-generated-kotlin.md.
@file:Suppress("ALL")
package screens.support

import androidx.compose.runtime.*
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.LinearGradientShader
import androidx.compose.ui.graphics.Path as Outline
import androidx.compose.ui.graphics.Shader
import androidx.compose.ui.graphics.ShaderBrush
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.PathNode
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue

/** The size and place of an element inside its parent, in Slint's logical pixels (dp here). */
data class Geom(val height: Float = 0f, val width: Float = 0f, val x: Float = 0f, val y: Float = 0f) { companion object { val ZERO = Geom() } }
data class LogicalPosition(val x: Float = 0f, val y: Float = 0f)
data class KeyboardModifiers(val alt: Boolean = false, val control: Boolean = false, val meta: Boolean = false, val shift: Boolean = false)
data class KeyEvent(val text: String = "", val modifiers: KeyboardModifiers = KeyboardModifiers(), val repeat: Boolean = false)
data class PointerEvent(val button: E_PointerEventButton = E_PointerEventButton.Other, val kind: E_PointerEventKind = E_PointerEventKind.Cancel, val modifiers: KeyboardModifiers = KeyboardModifiers(), val touch_finger_id: Int = 0)
data class PointerScrollEvent(val delta_x: Float = 0f, val delta_y: Float = 0f, val modifiers: KeyboardModifiers = KeyboardModifiers())
data class Size(val height: Float = 0f, val width: Float = 0f)
data class ColorRgba(val alpha: Float = 0f, val blue: Int = 0, val green: Int = 0, val red: Int = 0)
data class Oklch(val alpha: Float = 0f, val chroma: Float = 0f, val hue: Float = 0f, val lightness: Float = 0f)

/** An image named in a .slint file, or a bitmap handed over by the host, such as a cover. */
class Img(val name: String? = null, val bitmap: ImageBitmap? = null) { companion object { val NONE = Img() } }

val NO_BRUSH: Brush = SolidColor(Color.Transparent)
fun Brush.color(): Color = (this as? SolidColor)?.value ?: Color.Transparent
fun linearGradient(angle: Float, vararg stops: Pair<Float, Color>): Brush = object : ShaderBrush() {
    override fun createShader(size: androidx.compose.ui.geometry.Size): Shader {
        val r = Math.toRadians((angle + 180.0) % 360.0); val s = kotlin.math.sin(r).toFloat(); val c = kotlin.math.cos(r).toFloat()
        val l = (kotlin.math.abs(size.width * s) + kotlin.math.abs(size.height * c)) / 2
        val m = androidx.compose.ui.geometry.Offset(size.width / 2, size.height / 2); val d = androidx.compose.ui.geometry.Offset(s * l, -c * l)
        return LinearGradientShader(m + d, m - d, stops.map { it.second }, stops.map { it.first })
    }
}

class PathEl(val kind: String, val x: Float = 0f, val y: Float = 0f, val control_x: Float = 0f, val control_y: Float = 0f, val control_1_x: Float = 0f, val control_1_y: Float = 0f, val control_2_x: Float = 0f, val control_2_y: Float = 0f,
    val radius_x: Float = 0f, val radius_y: Float = 0f, val large_arc: Boolean = false, val sweep: Boolean = false, val x_rotation: Float = 0f)
class PathData private constructor(val path: Outline) {
    /** Path events and points as Slint's compiler writes a path it could read at build time (order of lyon's events: begin, line, quadratic, cubic, end, end closed). */
    constructor(events: String, points: String) : this(Outline().apply {
        val p = points.split(',').map { it.toFloat() }; var i = 0; fun n() = p[i++]
        for (e in events.split(',')) when (e.toInt()) {
            0 -> moveTo(n(), n()); 1 -> { i += 2; lineTo(n(), n()) }
            2 -> { i += 2; val a = n(); val b = n(); quadraticTo(a, b, n(), n()) }
            3 -> { i += 2; val a = n(); val b = n(); val c = n(); val d = n(); cubicTo(a, b, c, d, n(), n()) }
            5 -> close()
        }
    })
    companion object {
        val NONE = PathData(Outline())
        // Not kept: a chart that moves on every second would fill the memory with old outlines.
        fun parse(s: String): PathData = PathData(PathParser().parsePathString(s).toPath())
        fun of(vararg e: PathEl): PathData {
            val nodes = ArrayList<PathNode>()
            for (it in e) nodes += when (it.kind) {
                "MoveTo" -> PathNode.MoveTo(it.x, it.y)
                "LineTo" -> PathNode.LineTo(it.x, it.y)
                "ArcTo" -> PathNode.ArcTo(it.radius_x, it.radius_y, it.x_rotation, it.large_arc, it.sweep, it.x, it.y)
                "CubicTo" -> PathNode.CurveTo(it.control_1_x, it.control_1_y, it.control_2_x, it.control_2_y, it.x, it.y)
                "QuadraticTo" -> PathNode.QuadTo(it.control_x, it.control_y, it.x, it.y)
                else -> PathNode.Close
            }
            return PathData(PathParser().addPathNodes(nodes).toPath())
        }
    }
}

// ---- Slint's native elements, with the properties the player's screens use ----

sealed class Item {
    internal var node: Node? = null
    internal val focus = FocusRequester()
    /** Focus moves by request here; the reason a stop is told is the last thing the person did. */
    fun requestFocus(ctx: SlintContext) { if (!tryFocus(ctx)) ctx.later(0f) { withFrameNanos {}; tryFocus(ctx) } }
    /** Compose refuses while the element is not on screen yet, as it is when an `init` asks. */
    private fun tryFocus(ctx: SlintContext): Boolean { ctx.reason = E_FocusReason.Programmatic; return runCatching { focus.requestFocus() }.getOrDefault(false).also { ctx.reason = null } }
    fun clearFocus(ctx: SlintContext) { ctx.clearFocus?.invoke() }
    open fun layoutInfo(ctx: SlintContext, horizontal: Boolean, constraint: Float): LayoutInfo = LayoutInfo(stretch = 1f)
    /** Where the element is in the window: the places of every element around it added up, as Slint does. */
    fun absolutePosition(ctx: SlintContext): LogicalPosition {
        var x = 0f; var y = 0f; var n = node
        while (n != null) { val p = n.place; x += p.owner.x(p.index); y += p.owner.y(p.index); n = n.around }
        return LogicalPosition(x, y)
    }
}
interface Corners { val border_radius: Prop<Float>; val border_top_left_radius: Prop<Float>; val border_top_right_radius: Prop<Float>; val border_bottom_left_radius: Prop<Float>; val border_bottom_right_radius: Prop<Float>; val each: Boolean
    fun radii(px: Float): FloatArray = if (each) floatArrayOf(border_top_left_radius.value * px, border_top_right_radius.value * px, border_bottom_right_radius.value * px, border_bottom_left_radius.value * px) else (border_radius.value * px).let { floatArrayOf(it, it, it, it) } }
class CornerProps(override val each: Boolean) : Corners { override val border_radius = Prop(0f); override val border_top_left_radius = Prop(0f); override val border_top_right_radius = Prop(0f); override val border_bottom_left_radius = Prop(0f); override val border_bottom_right_radius = Prop(0f) }

open class Empty : Item()
open class Rectangle : Item() { val background = Prop(NO_BRUSH) }
abstract class Bordered(each: Boolean) : Item(), Corners by CornerProps(each) { val background = Prop(NO_BRUSH); val border_color = Prop(NO_BRUSH); val border_width = Prop(0f) }
class BasicBorderRectangle : Bordered(false)
class BorderRectangle : Bordered(true)
/** A component the app draws with a Compose part of its own. */
class Part(val content: @androidx.compose.runtime.Composable () -> Unit) : Item()
class WindowItem : Item() { val width = Prop(0f); val height = Prop(0f); val background = Prop(NO_BRUSH); val title = Prop(""); val icon = Prop(Img.NONE); val default_font_family = Prop(""); val default_font_size = Prop(0f); val default_font_weight = Prop(0); /** Only a desktop has these. */ val always_on_top = Prop(false); val no_frame = Prop(false) }
class Clip : Item(), Corners by CornerProps(true) { val clip = Prop(false); val border_width = Prop(0f); val is_visibility_clip = Prop(false) }
class Opacity : Item() { val opacity = Prop(1f) }
class BoxShadow : Item(), Corners by CornerProps(true) { val background = Prop(NO_BRUSH); val color = Prop(Color.Transparent); val blur = Prop(0f); val spread = Prop(0f); val offset_x = Prop(0f); val offset_y = Prop(0f) }
class Path : Item() {
    val elements = Prop(PathData.NONE); val fill = Prop(NO_BRUSH); val fill_rule = Prop(E_FillRule.Nonzero); val stroke = Prop(NO_BRUSH); val stroke_width = Prop(0f); val stroke_miter_limit = Prop(4f)
    val stroke_line_cap = Prop(E_LineCap.Butt); val stroke_line_join = Prop(E_LineJoin.Miter); val anti_alias = Prop(true); val fit = Prop(E_ImageFit.Contain)
    val viewbox_x = Prop(0f); val viewbox_y = Prop(0f); val viewbox_width = Prop(0f); val viewbox_height = Prop(0f)
}
class ImageItem : Item() {
    val source = Prop(Img.NONE); val width = Prop(0f); val height = Prop(0f); val image_fit = Prop(E_ImageFit.Fill); val colorize = Prop(NO_BRUSH)
    override fun layoutInfo(ctx: SlintContext, horizontal: Boolean, constraint: Float): LayoutInfo {
        val s = ctx.imageSize(source.value); if (s.width == 0f || s.height == 0f) return LayoutInfo()
        return LayoutInfo(preferred = if (horizontal) s.width else s.height * (if (constraint >= 0f) constraint else width.value) / s.width)
    }
}
class TooltipArea : Item() { val text = Prop(AnnotatedString("")); val delay = Prop(0f); val offset = Prop(0f); val has_hover = Prop(false); val mouse_x = Prop(0f); val mouse_y = Prop(0f); val show = Cb<() -> Unit>(); val hide = Cb<() -> Unit>() }
class TouchArea : Item() {
    val enabled = Prop(true); val pressed = Prop(false); val has_hover = Prop(false); val mouse_cursor = Prop(E_BuiltInMouseCursor.Default)
    val mouse_x = Prop(0f); val mouse_y = Prop(0f); val pressed_x = Prop(0f); val pressed_y = Prop(0f)
    val clicked = Cb<() -> Unit>(); val double_clicked = Cb<() -> Unit>(); val moved = Cb<() -> Unit>(); val pointer_event = Cb<(PointerEvent) -> Unit>(); val scroll_event = Cb<(PointerScrollEvent) -> E_EventResult>()
}
class FocusScope : Item() {
    val enabled = Prop(true); val has_focus = Prop(false); val focus_on_click = Prop(true); val focus_on_tab_navigation = Prop(true)
    val key_pressed = Cb<(KeyEvent) -> E_EventResult>(); val key_released = Cb<(KeyEvent) -> E_EventResult>(); val capture_key_pressed = Cb<(KeyEvent) -> E_EventResult>(); val capture_key_released = Cb<(KeyEvent) -> E_EventResult>()
    val focus_gained = Cb<(E_FocusReason) -> Unit>(); val focus_lost = Cb<(E_FocusReason) -> Unit>(); val focus_changed_event = Cb<(E_FocusReason) -> Unit>()
}
class Flickable : Item() { val content_x = Prop(0f); val content_y = Prop(0f); val content_width = Prop(0f); val content_height = Prop(0f); val interactive = Prop(true); val mouse_drag_pan_enabled = Prop(true); val flicked = Cb<() -> Unit>() }

/** What the three text elements share; the text itself is measured and drawn by Compose. */
abstract class TextBase : Item() {
    val width = Prop(0f); val height = Prop(0f); val font_size = Prop(0f); val font_weight = Prop(0); val font_family = Prop(""); val font_italic = Prop(false); val letter_spacing = Prop(0f); val line_height_factor = Prop(0f)
    val horizontal_alignment = Prop(E_TextHorizontalAlignment.Start); val vertical_alignment = Prop(E_TextVerticalAlignment.Top); val wrap = Prop(E_TextWrap.NoWrap); val overflow = Prop(E_TextOverflow.Clip)
    val color = Prop(NO_BRUSH)
    /** At most this many lines, or as many as there are. */
    val max_lines = Prop(0); internal val most: Int get() = max_lines.value.let { if (it > 0) it else Int.MAX_VALUE }
    abstract fun content(): AnnotatedString
    override fun layoutInfo(ctx: SlintContext, horizontal: Boolean, constraint: Float) = ctx.text.layoutInfo(this, horizontal, constraint)
}
open class SimpleText : TextBase() { val text = Prop(""); override fun content() = AnnotatedString(text.value) }
class ComplexText : SimpleText() { val stroke = Prop(NO_BRUSH); val stroke_width = Prop(0f) }
class StyledTextItem : TextBase() { val text = Prop(AnnotatedString("")); val default_color = color; val default_font_size = font_size; val default_font_family = font_family; val link_color = Prop(Color.Blue); val selection_background_color = Prop(Color.Transparent); val selection_foreground_color = Prop(Color.Transparent); val link_clicked = Cb<(String) -> Unit>(); override fun content() = text.value }
/** A key with the keys held beside it, as `@keys(Control + S)` writes it. */
data class Keys(val key: String = "", val modifiers: KeyboardModifiers = KeyboardModifiers()) { companion object { val NONE = Keys() } }
data class MenuEntry(val checkable: Boolean = false, val checked: Boolean = false, val enabled: Boolean = true, val has_sub_menu: Boolean = false, val icon: Img = Img.NONE, val id: String = "", val is_separator: Boolean = false, val role: E_MenuItemRole = E_MenuItemRole.values()[0], val shortcut: Keys = Keys.NONE, val title: String = "")
/** One line of a menu. It is never drawn: the menu asks for its values when it opens. */
class MenuItem : Item() {
    val title = Prop(""); val enabled = Prop(true); val checkable = Prop(false); val checked = Prop(false); val icon = Prop(Img.NONE); val shortcut = Prop(Keys.NONE); val role = Prop(E_MenuItemRole.values()[0]); val activated = Cb<() -> Unit>()
}
class ContextMenu : Item() {
    val enabled = Prop(true); val is_menu_bar = Prop(false); val show = Cb<(LogicalPosition) -> Unit>(); val activated = Cb<(MenuEntry) -> Unit>(); val sub_menu = Cb<(MenuEntry) -> List<MenuEntry>>()
    private var shown by mutableStateOf<Popup.Shown?>(null)
    val isOpen: Boolean get() = shown != null
    /** A menu is a small window of its own: as large as it asks to be, and never larger than the window it opens in. */
    fun open(ctx: SlintContext, view: Sub, at: LogicalPosition) {
        close(ctx)
        (view.tree.item as? WindowItem)?.let { w -> w.width.bind { minOf(view.layoutInfo(true).preferredBounded, ctx.window!!.width.value) }; w.height.bind { minOf(view.layoutInfo(false).preferredBounded, ctx.window!!.height.value) } }
        shown = Popup.Shown(view, E_PopupClosePolicy.CloseOnClickOutside, this, { at }, false) { close(ctx) }.also { ctx.popups += it }
    }
    fun close(ctx: SlintContext) { shown?.let { ctx.popups -= it }; shown = null }
}
/** Where the lines of an open menu come from. */
interface MenuSource { fun entries(of: MenuEntry?): List<MenuEntry>; fun choose(e: MenuEntry) }
class MenuGiven(private val all: List<MenuEntry>, private val by: ContextMenu) : MenuSource {
    override fun entries(of: MenuEntry?) = if (of == null) all else by.sub_menu.f?.invoke(of).orEmpty()
    override fun choose(e: MenuEntry) { by.activated.f?.invoke(e) }
}
/** The menu as the .slint file writes it: MenuItems, with `if` and `for` between them. */
class MenuTree(private val root: Sub) : MenuSource {
    private val known = ArrayList<Node>()
    private fun lines(n: Node): List<Node> = n.children.flatMap { c -> when (c) { is Node -> listOf(c); is Rep<*, *> -> c.instances.map { it.tree } } }
    override fun entries(of: MenuEntry?) = lines(if (of == null) root.tree else known[of.id.toInt()]).mapNotNull { n ->
        val m = n.item as? MenuItem ?: return@mapNotNull null; known += n
        MenuEntry(m.checkable.value, m.checked.value, m.enabled.value, n.children.isNotEmpty(), m.icon.value, "${known.size - 1}", m.title.value == LINE, m.role.value, m.shortcut.value, m.title.value)
    }
    override fun choose(e: MenuEntry) { val m = known[e.id.toInt()].item as MenuItem; if (m.checkable.value) m.checked.set(!m.checked.value); m.activated.f?.invoke() }
    private companion object {
        /** What Slint's compiler writes for a MenuSeparator. */
        const val LINE = "\uE001⸺"
    }
}
class TextInput : TextBase() {
    val text = Prop(""); val enabled = Prop(true); val read_only = Prop(false); val single_line = Prop(true); val has_focus = Prop(false); val text_cursor_width = Prop(2f)
    val selection_background_color = Prop(Color.Transparent); val selection_foreground_color = Prop(Color.Transparent); val cursor_position_byte_offset = Prop(0); val anchor_position_byte_offset = Prop(0)
    val accepted = Cb<() -> Unit>(); val edited = Cb<() -> Unit>(); val key_pressed = Cb<(KeyEvent) -> E_EventResult>(); val key_released = Cb<(KeyEvent) -> E_EventResult>()
    internal var field by mutableStateOf(TextFieldValue(""))
    internal var says: Acc? = null
    /** What an input method has written but not settled on yet. */
    val preedit_text = Prop(""); val cursor_position_changed = Cb<(LogicalPosition) -> Unit>(); val has_selection: Boolean get() = anchor_position_byte_offset.value != cursor_position_byte_offset.value
    fun select(anchor: Int, cursor: Int) { val t = text.value; val r = TextRange(charOf(t, anchor), charOf(t, cursor)); field = TextFieldValue(t, r); anchor_position_byte_offset.set(byteOf(t, r.start)); cursor_position_byte_offset.set(byteOf(t, r.end)) }
    override fun content() = AnnotatedString(text.value)
    private val marked: TextRange get() { val t = text.value; val a = charOf(t, anchor_position_byte_offset.value); val b = charOf(t, cursor_position_byte_offset.value); return TextRange(minOf(a, b), maxOf(a, b)) }
    fun copy(ctx: SlintContext, remove: Boolean) { val r = marked; if (r.collapsed) return; ctx.clipboard = text.value.substring(r.start, r.end); if (remove && !read_only.value) replace(r, "") }
    fun paste(ctx: SlintContext) { if (!read_only.value) ctx.clipboard?.let { replace(marked, it) } }
    private val before = ArrayList<TextFieldValue>(); private val after = ArrayList<TextFieldValue>()
    /** Called with what stands in the field just before the person changes it. */
    internal fun note(old: TextFieldValue) { before += old; after.clear(); if (before.size > 200) before.removeAt(0) }
    fun undo(redo: Boolean) { val from = if (redo) after else before; val v = from.removeLastOrNull() ?: return; (if (redo) before else after) += TextFieldValue(text.value, marked); field = v; text.set(v.text); edited.f?.invoke() }
    private fun replace(r: TextRange, by: String) { val t = text.value; note(TextFieldValue(t, r)); text.set(t.replaceRange(r.start, r.end, by)); val at = byteOf(text.value, r.start + by.length); select(at, at); edited.f?.invoke() }
}
/** Slint counts text positions in UTF-8 bytes, Compose in UTF-16 units. */
internal fun byteOf(s: String, at: Int) = s.substring(0, at.coerceIn(0, s.length)).toByteArray().size
internal fun charOf(s: String, at: Int): Int { var b = 0; var i = 0; while (i < s.length && b < at) { val c = s.codePointAt(i); b += if (c < 0x80) 1 else if (c < 0x800) 2 else if (c < 0x10000) 3 else 4; i += Character.charCount(c) }; return i }
