// Generated from .slint by slint-compose. Do not edit.
@file:Suppress("ALL")
package screens

import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.AnnotatedString
import screens.support.*
data class S_TrackListRow(val current: Boolean = false, val index: Int = 0, val kind: Int = 0, val supporting: String = "", val title: String = "", val title_lines: Int = 0)
class C_Focus(val g: Globals) : GlobalBase() {
    val ctx get() = g.ctx
    val p_before_message = Prop<Int>(0)
    val p_label = Prop<String>("")
    val p_message_id = Prop<String>("")
    val p_message_on_action = Prop<Boolean>(false)
    val p_player_active = Prop<Boolean>(false)
    val p_return_tick = Prop<Int>(0)
    val p_return_to = Prop<Int>(0)
    val p_ring_visible = Prop<Boolean>(false)
    val p_settings_row = Prop<String>("")
    val p_stops_made = Prop<Int>(0)
    val p_zone = Prop<Int>(0)
    val cb_zone_changed = Cb<(Int) -> Unit>()
    private fun init0() {
        p_before_message.init(0)
        p_label.init("")
        p_message_id.init("")
        p_message_on_action.init(false)
        p_player_active.init(true)
        p_return_tick.init(0)
        p_return_to.init(0)
        p_ring_visible.init(false)
        p_settings_row.init("")
        p_stops_made.init(0)
        p_zone.init(0)
    }
    init { init0() }
    override fun start(r: Running) { r.onChange({ p_label.value }) { run { run { cb_zone_changed.f?.invoke(p_zone.value); Unit } } }; r.onChange({ p_ring_visible.value }) { run { run { cb_zone_changed.f?.invoke(p_zone.value); Unit } } }; r.onChange({ p_settings_row.value }) { run { run { cb_zone_changed.f?.invoke(p_zone.value); Unit } } }; r.onChange({ p_zone.value }) { run { run { cb_zone_changed.f?.invoke(p_zone.value); Unit } } };  }
    val before_message get() = p_before_message
    val label get() = p_label
    val message_id get() = p_message_id
    val message_on_action get() = p_message_on_action
    val player_active get() = p_player_active
    val return_tick get() = p_return_tick
    val return_to get() = p_return_to
    val ring_visible get() = p_ring_visible
    val settings_row get() = p_settings_row
    val stops_made get() = p_stops_made
    val zone get() = p_zone
    val zone_changed get() = cb_zone_changed
}

class C_Sp(val g: Globals) : GlobalBase() {
    val ctx get() = g.ctx
    val p_from = Prop<List<Float>>(emptyList())
    val p_to = Prop<List<Float>>(emptyList())
    fun f_between(a0: Float, a1: Int): Float { return run { val tmp_Sp_from = p_from.value; val tmp_Sp_to = p_to.value; ((tmp_Sp_to.at(a1) { 0f } + (((tmp_Sp_to.at((a1.toFloat() + 1.0f).toInt()) { 0f } - tmp_Sp_to.at(a1) { 0f }) * (a0 - tmp_Sp_from.at(a1) { 0f })) / (tmp_Sp_from.at((a1.toFloat() + 1.0f).toInt()) { 0f } - tmp_Sp_from.at(a1) { 0f }))) * 1.0f) } }
    fun f_of(a0: Float): Float { return run { val tmp_Sp_from = p_from.value; (if ((!(a0 < tmp_Sp_from.at(0) { 0f }))) (if ((a0 < 10.0f)) f_between(a0, 0) else (if ((a0 < 12.0f)) f_between(a0, 1) else (if ((a0 < 14.0f)) f_between(a0, 2) else (if ((a0 < 18.0f)) f_between(a0, 3) else (if ((a0 < 20.0f)) f_between(a0, 4) else (if ((a0 < 24.0f)) f_between(a0, 5) else (if ((a0 < 30.0f)) f_between(a0, 6) else f_between(a0, 7)))))))) else (((a0 * p_to.value.at(0) { 0f }) / tmp_Sp_from.at(0) { 0f }) * 1.0f)) } }
    private fun init0() {
        p_from.bind { listOf<Float>(8.0f, 10.0f, 12.0f, 14.0f, 18.0f, 20.0f, 24.0f, 30.0f, 100.0f) }
        p_to.bind { listOf<Float>(8.0f, 10.0f, 12.0f, 14.0f, 18.0f, 20.0f, 24.0f, 30.0f, 100.0f) }
    }
    init { init0() }
    val from get() = p_from
    val to get() = p_to
}

class C_TrackLayout(val g: Globals) : GlobalBase() {
    val ctx get() = g.ctx
    val p_applied_tick = Prop<Int>(0)
    val p_built_rows = Prop<Int>(0)
    val p_generation = Prop<Int>(0)
    val p_scroll_y = Prop<Float>(0f)
    val p_total_height = Prop<Float>(0f)
    val p_wired = Prop<Boolean>(false)
    val cb_row_at = Cb<(Float, Int) -> Int>()
    val cb_top_of = Cb<(Int, Int) -> Float>()
    val cb_viewport_changed = Cb<(Int, Int) -> Unit>()
    private fun init0() {
        p_applied_tick.init(0)
        p_built_rows.init(0)
        p_generation.init(0)
        p_scroll_y.init(0.0f)
        p_total_height.init(0.0f)
        p_wired.init(false)
    }
    init { init0() }
    val applied_tick get() = p_applied_tick
    val built_rows get() = p_built_rows
    val generation get() = p_generation
    val row_at get() = cb_row_at
    val scroll_y get() = p_scroll_y
    val top_of get() = cb_top_of
    val total_height get() = p_total_height
    val viewport_changed get() = cb_viewport_changed
    val wired get() = p_wired
}

class C_Palette_4(val g: Globals) : GlobalBase() {
    val ctx get() = g.ctx
    val p_color_scheme = Prop<E_ColorScheme>(E_ColorScheme.Unknown)
    private fun init0() {
        p_color_scheme.bind { ctx.colorScheme }
    }
    init { init0() }
}

class C_Theme_5(val g: Globals) : GlobalBase() {
    val ctx get() = g.ctx
    val p_body_medium = Prop<Float>(0f)
    val p_body_small = Prop<Float>(0f)
    val p_label_large = Prop<Float>(0f)
    val p_on_primary = Prop<Color>(Color.Transparent)
    val p_primary = Prop<Color>(Color.Transparent)
    private fun init0() {
        p_body_medium.bind { g.g_Sp.f_of(14.0f) }
        p_body_small.bind { g.g_Sp.f_of(12.0f) }
        p_label_large.bind { g.g_Sp.f_of(14.0f) }
        p_on_primary.bind { (if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFF1F2D52) else Color(0xFFFFFFFF)) }
        p_primary.bind { (if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFFBAC5EE) else Color(0xFF455481)) }
    }
    init { init0() }
}

class C_TextSize_7(val g: Globals) : GlobalBase() {
    val ctx get() = g.ctx
    fun f_line_height(a0: Float): Float { return maxOf(24.0f, (a0 * 1.3f)) }
    init {  }
}

class C_LastInput_8(val g: Globals) : GlobalBase() {
    val ctx get() = g.ctx
    val p_touch = Prop<Boolean>(false)
    private fun init0() {
        p_touch.init(false)
    }
    init { init0() }
}

class Globals(val ctx: SlintContext) {
    val g_Focus = C_Focus(this)
    val g_Sp = C_Sp(this)
    val g_TrackLayout = C_TrackLayout(this)
    val g_Palette_4 = C_Palette_4(this)
    val g_Theme_5 = C_Theme_5(this)
    val g_TextSize_7 = C_TextSize_7(this)
    val g_LastInput_8 = C_LastInput_8(this)
    val all: List<GlobalBase> = listOf(g_Focus, g_Sp, g_TrackLayout, g_Palette_4, g_Theme_5, g_TextSize_7, g_LastInput_8)
}

class C_FocusRing_root_1(val g: Globals) : Sub() {
    val ctx: SlintContext get() = g.ctx
    val p_root_1_active = Prop<Boolean>(false)
    val p_root_1_height = Prop<Float>(0f)
    val p_root_1_inside = Prop<Boolean>(false)
    val p_root_1_width = Prop<Float>(0f)
    val i_root_1 = Empty()
    val i_outer_ring_visibility_2 = Clip()
    val i_outer_ring_3 = BorderRectangle()
    val i_ring_box_visibility_4 = Clip()
    val i_ring_box_5 = BorderRectangle()
    fun f_inner_radius(a0: Float): Float { return (if (p_root_1_inside.value) maxOf(0.0f, (f_near_radius(a0) - 1.0f)) else f_near_radius(a0)) }
    fun f_near_radius(a0: Float): Float { return (if ((!p_root_1_inside.value)) (if ((a0 > 0.0f)) (a0 + 2.0f) else 2.0f) else a0) }
    private fun init0() {
        p_root_1_active.init(false)
        p_root_1_inside.init(false)
        i_outer_ring_visibility_2.clip.bind { (!p_root_1_active.value) }
        i_outer_ring_visibility_2.is_visibility_clip.init(true)
        i_outer_ring_3.background.init(SolidColor(Color(0x00000000)))
        i_outer_ring_3.border_bottom_left_radius.bind { (f_near_radius(0.0f) + (if (p_root_1_inside.value) 0.0f else 1.0f)) }
        i_outer_ring_3.border_bottom_right_radius.bind { (f_near_radius(0.0f) + (if (p_root_1_inside.value) 0.0f else 1.0f)) }
        i_outer_ring_3.border_color.bind { SolidColor(g.g_Theme_5.p_on_primary.value) }
        i_outer_ring_3.border_top_left_radius.bind { (f_near_radius(0.0f) + (if (p_root_1_inside.value) 0.0f else 1.0f)) }
        i_outer_ring_3.border_top_right_radius.bind { (f_near_radius(0.0f) + (if (p_root_1_inside.value) 0.0f else 1.0f)) }
        i_outer_ring_3.border_width.init(1.0f)
        i_ring_box_visibility_4.clip.bind { (!p_root_1_active.value) }
        i_ring_box_visibility_4.is_visibility_clip.init(true)
        i_ring_box_5.background.init(SolidColor(Color(0x00000000)))
        i_ring_box_5.border_bottom_left_radius.bind { f_inner_radius(0.0f) }
        i_ring_box_5.border_bottom_right_radius.bind { f_inner_radius(0.0f) }
        i_ring_box_5.border_color.bind { SolidColor(g.g_Theme_5.p_primary.value) }
        i_ring_box_5.border_top_left_radius.bind { f_inner_radius(0.0f) }
        i_ring_box_5.border_top_right_radius.bind { f_inner_radius(0.0f) }
        i_ring_box_5.border_width.init(2.0f)
    }
    init { init0() }
    override fun w(i: Int): Float = when (i) { 0 -> p_root_1_width.value; 3 -> (p_root_1_width.value + (2.0f * (if (p_root_1_inside.value) 0.0f else 3.0f))); 4 -> (p_root_1_width.value + (2.0f * (if (p_root_1_inside.value) (-1.0f) else 2.0f))); else -> 0f }
    override fun h(i: Int): Float = when (i) { 0 -> p_root_1_height.value; 3 -> (p_root_1_height.value + (2.0f * (if (p_root_1_inside.value) 0.0f else 3.0f))); 4 -> (p_root_1_height.value + (2.0f * (if (p_root_1_inside.value) (-1.0f) else 2.0f))); else -> 0f }
    override fun x(i: Int): Float = when (i) { 3 -> (-(if (p_root_1_inside.value) 0.0f else 3.0f)); 4 -> (-(if (p_root_1_inside.value) (-1.0f) else 2.0f)); else -> 0f }
    override fun y(i: Int): Float = when (i) { 3 -> (-(if (p_root_1_inside.value) 0.0f else 3.0f)); 4 -> (-(if (p_root_1_inside.value) (-1.0f) else 2.0f)); else -> 0f }
    override fun acc(i: Int): Acc? = when (i) { else -> null }
    override fun layoutInfo(horizontal: Boolean): LayoutInfo = if (horizontal) LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f) else LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f)
    override fun start(r: Running) {  }
}

class C_FullNameTip_root_1(val g: Globals) : Sub() {
    val ctx: SlintContext get() = g.ctx
    val p_root_1_label_2_implicit_layoutinfo_v = Prop<LayoutInfo>(LayoutInfo())
    val p_root_1_text = Prop<String>("")
    val p_root_1_width = Prop<Float>(0f)
    val p_root_1_x = Prop<Float>(0f)
    val p_root_1_y = Prop<Float>(0f)
    val i_root_1 = BasicBorderRectangle()
    val i_label_2 = ComplexText()
    private fun init0() {
        i_root_1.background.bind { SolidColor((if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFF1E1F25) else Color(0xFFE8E7EE))) }
        i_root_1.border_color.bind { SolidColor((if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFF44464F) else Color(0xFFC5C6D0))) }
        i_root_1.border_radius.init(4.0f)
        i_root_1.border_width.init(1.0f)
        p_root_1_label_2_implicit_layoutinfo_v.bind { i_label_2.layoutInfo(ctx, false, (-1.0f)) }
        p_root_1_width.bind { minOf(420.0f, (i_label_2.layoutInfo(ctx, true, (-1.0f)).preferred + 16.0f)) }
        i_label_2.color.bind { SolidColor((if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFFE4E5F0) else Color(0xFF30323B))) }
        i_label_2.font_size.bind { g.g_Theme_5.p_body_medium.value }
        i_label_2.height.bind { maxOf(p_root_1_label_2_implicit_layoutinfo_v.value.preferred, p_root_1_label_2_implicit_layoutinfo_v.value.min) }
        i_label_2.line_height_factor.init(1.0f)
        i_label_2.text.bind { p_root_1_text.value }
        i_label_2.width.bind { (p_root_1_width.value - 16.0f) }
        i_label_2.wrap.init(E_TextWrap.WordWrap)
    }
    init { init0() }
    override fun w(i: Int): Float = when (i) { 0 -> p_root_1_width.value; 1 -> (p_root_1_width.value - 16.0f); else -> 0f }
    override fun h(i: Int): Float = when (i) { 0 -> (p_root_1_label_2_implicit_layoutinfo_v.value.preferred + 16.0f); 1 -> i_label_2.height.value; else -> 0f }
    override fun x(i: Int): Float = when (i) { 0 -> p_root_1_x.value; 1 -> 8.0f; else -> 0f }
    override fun y(i: Int): Float = when (i) { 0 -> p_root_1_y.value; 1 -> 8.0f; else -> 0f }
    override fun acc(i: Int): Acc? = when (i) { else -> null }
    override fun layoutInfo(horizontal: Boolean): LayoutInfo = if (horizontal) run { val layout_info = LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f); LayoutInfo(max = p_root_1_width.value, max_percent = layout_info.max_percent, min = p_root_1_width.value, min_percent = layout_info.min_percent, preferred = layout_info.preferred, stretch = layout_info.stretch) } else run { val layout_info = LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f); LayoutInfo(max = (p_root_1_label_2_implicit_layoutinfo_v.value.preferred + 16.0f), max_percent = layout_info.max_percent, min = (p_root_1_label_2_implicit_layoutinfo_v.value.preferred + 16.0f), min_percent = layout_info.min_percent, preferred = layout_info.preferred, stretch = layout_info.stretch) }
    override fun start(r: Running) {  }
}

class C_TrackListPane_root_1_item_10_rectangle_11(val parent: C_TrackListPane_root_1_item_10) : Sub() {
    val g: Globals get() = parent.g
    val ctx: SlintContext get() = g.ctx
    val p_rectangle_11_optimized_hold_12_interval = Prop<Float>(0f)
    val p_rectangle_11_optimized_hold_12_running = Prop<Boolean>(false)
    val p_rectangle_11_row_touch_14_absolute_position = Prop<LogicalPosition>(LogicalPosition())
    val p_rectangle_11_row_touch_14_suppress = Prop<Boolean>(false)
    val cb_rectangle_11_optimized_hold_12_triggered = Cb<() -> Unit>()
    val cb_rectangle_11_row_touch_14_accessible_action_default = Cb<() -> Unit>()
    val i_rectangle_11 = Empty()
    val i_rectangle_13 = BorderRectangle()
    val i_row_touch_14 = TouchArea()
    val t0 = Timer({ 500.0f }, { p_rectangle_11_optimized_hold_12_running.value }) { run { cb_rectangle_11_optimized_hold_12_triggered.f?.invoke(); Unit } }
    private fun init0() {
        i_rectangle_13.background.anim = { PropertyAnimation(angle_interpolation = E_AngleInterpolation.Linear, delay = 0.0f.toInt(), direction = E_AnimationDirection.Normal, duration = 100.0f.toInt(), easing = LINEAR, enabled = (true && (!ctx.reducedMotion)), iteration_count = 1.0f) }
        p_rectangle_11_optimized_hold_12_interval.init(500.0f)
        p_rectangle_11_optimized_hold_12_running.init(false)
        cb_rectangle_11_optimized_hold_12_triggered.f = {  run { p_rectangle_11_optimized_hold_12_running.set(false); p_rectangle_11_row_touch_14_suppress.set(true); run { parent.parent.cb_root_1_open_menu.f?.invoke(parent.p_item_10_entry.value.index, (p_rectangle_11_row_touch_14_absolute_position.value.x + i_row_touch_14.mouse_x.value), (p_rectangle_11_row_touch_14_absolute_position.value.y + i_row_touch_14.mouse_y.value)); Unit } }; Unit }
        p_rectangle_11_row_touch_14_absolute_position.bind { i_row_touch_14.absolutePosition(ctx) }
        cb_rectangle_11_row_touch_14_accessible_action_default.f = {  run { parent.parent.cb_root_1_play.f?.invoke(parent.p_item_10_entry.value.index); Unit }; Unit }
        p_rectangle_11_row_touch_14_suppress.init(false)
        i_rectangle_13.background.anim = { PropertyAnimation(angle_interpolation = E_AngleInterpolation.Linear, delay = 0.0f.toInt(), direction = E_AnimationDirection.Normal, duration = 100.0f.toInt(), easing = LINEAR, enabled = (true && (!ctx.reducedMotion)), iteration_count = 1.0f) }; i_rectangle_13.background.bind { (if (i_row_touch_14.pressed.value) bf_ColorWithAlpha(SolidColor((if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFFE4E5F0) else Color(0xFF30323B))), 0.12f) else (if (i_row_touch_14.has_hover.value) bf_ColorWithAlpha(SolidColor((if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFFE4E5F0) else Color(0xFF30323B))), 0.08f) else SolidColor(Color(0x00000000)))) }
        i_rectangle_13.border_bottom_left_radius.init(0.0f)
        i_rectangle_13.border_bottom_right_radius.init(0.0f)
        i_rectangle_13.border_top_left_radius.init(0.0f)
        i_rectangle_13.border_top_right_radius.init(0.0f)
        i_row_touch_14.clicked.f = {  (if ((!p_rectangle_11_row_touch_14_suppress.value)) { run { g.g_Focus.p_ring_visible.set(false); run { parent.parent.cb_root_1_play.f?.invoke(parent.p_item_10_entry.value.index); Unit }; parent.parent.p_root_1_pointer_focus.set(true); parent.parent.i_list_stop_6.requestFocus(ctx); parent.parent.p_root_1_pointer_focus.set(false) }; Unit } else { Unit; Unit }); Unit }
        i_row_touch_14.enabled.init(true)
        i_row_touch_14.mouse_cursor.init(E_BuiltInMouseCursor.Pointer)
        i_row_touch_14.pointer_event.f = { a0 -> run { g.g_LastInput_8.p_touch.set(!near(a0.touch_finger_id.toFloat(), 0.0f)); (if (((a0.button == E_PointerEventButton.Right) && (a0.kind == E_PointerEventKind.Down))) { run { p_rectangle_11_row_touch_14_suppress.set(true); run { parent.parent.cb_root_1_open_menu.f?.invoke(parent.p_item_10_entry.value.index, (p_rectangle_11_row_touch_14_absolute_position.value.x + i_row_touch_14.mouse_x.value), (p_rectangle_11_row_touch_14_absolute_position.value.y + i_row_touch_14.mouse_y.value)); Unit } }; Unit } else { Unit; Unit }); (if (((a0.button == E_PointerEventButton.Left) && (a0.kind == E_PointerEventKind.Down))) { run { p_rectangle_11_row_touch_14_suppress.set(false); p_rectangle_11_optimized_hold_12_running.set(true) }; Unit } else { Unit; Unit }); (if (((a0.kind == E_PointerEventKind.Up) || (a0.kind == E_PointerEventKind.Cancel))) { p_rectangle_11_optimized_hold_12_running.set(false); Unit } else { Unit; Unit }) }; Unit }
    }
    init { init0() }
    override fun w(i: Int): Float = when (i) { 0 -> parent.parent.p_root_1_width.value; 1 -> parent.p_item_10_width.value; 2 -> parent.p_item_10_width.value; else -> 0f }
    override fun h(i: Int): Float = when (i) { 0 -> parent.p_item_10_height.value; 1 -> parent.p_item_10_height.value; 2 -> parent.p_item_10_height.value; else -> 0f }
    private fun acc2() = Acc(actionDefault = { run { cb_rectangle_11_row_touch_14_accessible_action_default.f?.invoke(); Unit }; Unit }, description = { (if (parent.p_item_10_entry.value.current) "Current track" else "") }, itemCount = { numberText(parent.parent.p_root_1_rows.value.size) }, itemIndex = { numberText((parent.parent.p_root_1_first_row.value.toFloat() + parent.p_model_data.value.toFloat()).toInt()) }, itemSelectable = { (if (parent.p_item_10_entry.value.current) "true" else "false") }, itemSelected = { (if (parent.p_item_10_entry.value.current) "true" else "false") }, label = { run { val tmp_item_10_entry = parent.p_item_10_entry.value; (if ((tmp_item_10_entry.supporting == "")) tmp_item_10_entry.title else ((tmp_item_10_entry.title + ", ") + tmp_item_10_entry.supporting)) } }, role = { E_AccessibleRole.ListItem })
    override fun acc(i: Int): Acc? = when (i) { 2 -> acc2(); else -> null }
    override fun layoutInfo(horizontal: Boolean): LayoutInfo = if (horizontal) LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f) else LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f)
    override fun start(r: Running) { 
        r.onChange({ p_rectangle_11_optimized_hold_12_interval.value }) { run { Unit } }

        r.onChange({ p_rectangle_11_optimized_hold_12_running.value }) { run { Unit } }

        r.timer(t0) }
    override val tree: Node by lazy { Node(i_rectangle_11, At(this, 0))(Node(i_rectangle_13, At(this, 1))(), Node(i_row_touch_14, At(this, 2))()) }
}

class C_TrackListPane_root_1_item_10_current_bar_16(val parent: C_TrackListPane_root_1_item_10) : Sub() {
    val g: Globals get() = parent.g
    val ctx: SlintContext get() = g.ctx
    val i_current_bar_16 = Rectangle()
    private fun init0() {
        i_current_bar_16.background.bind { SolidColor((if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFFBAC5EE) else Color(0xFF455481))) }
    }
    init { init0() }
    override fun w(i: Int): Float = when (i) { 0 -> 4.0f; else -> 0f }
    override fun h(i: Int): Float = when (i) { 0 -> parent.p_item_10_height.value; else -> 0f }
    override fun acc(i: Int): Acc? = when (i) { else -> null }
    override fun layoutInfo(horizontal: Boolean): LayoutInfo = if (horizontal) LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f) else LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f)
    override fun start(r: Running) {  }
    override val tree: Node by lazy { Node(i_current_bar_16, At(this, 0))() }
}

class C_TrackListPane_root_1_item_10_empty_19_tooltip_popup_overlay_0_area_21_tooltip_popup_overlay_0_22(val parent: C_TrackListPane_root_1_item_10_empty_19_tooltip_popup_overlay_0_area_21) : Sub() {
    val g: Globals get() = parent.g
    val ctx: SlintContext get() = g.ctx
    val p_tooltip_popup_overlay_0_22_empty_24_layout_cache = Prop<FloatArray>(FloatArray(0))
    val p_tooltip_popup_overlay_0_22_empty_24_layoutinfo_h = Prop<LayoutInfo>(LayoutInfo())
    val p_tooltip_popup_overlay_0_22_empty_24_layoutinfo_v = Prop<LayoutInfo>(LayoutInfo())
    val p_tooltip_popup_overlay_0_22_tooltip_popup_overlay_0_content_23_width = Prop<Float>(0f)
    val p_tooltip_popup_overlay_0_22_x = Prop<Float>(0f)
    val p_tooltip_popup_overlay_0_22_y = Prop<Float>(0f)
    val i_tooltip_popup_overlay_0_22 = WindowItem()
    val i_tooltip_popup_overlay_0_content_23 = BasicBorderRectangle()
    val i_styledtext_25 = StyledTextItem()
    val s_fullnametip_26 = C_FullNameTip_root_1(g)
    private fun init0() {
        p_tooltip_popup_overlay_0_22_empty_24_layout_cache.bind { solve_box_layout(BoxLayoutData(alignment = E_LayoutAlignment.Stretch, cells = listOf<LayoutItemInfo>(LayoutItemInfo(constraint = i_styledtext_25.layoutInfo(ctx, true, (-1.0f)))), padding = Padding(begin = 8.0f, end = 8.0f), size = p_tooltip_popup_overlay_0_22_tooltip_popup_overlay_0_content_23_width.value, spacing = 0.0f), listOf<Int>()) }
        p_tooltip_popup_overlay_0_22_empty_24_layoutinfo_h.bind { box_layout_info(listOf<LayoutItemInfo>(LayoutItemInfo(constraint = i_styledtext_25.layoutInfo(ctx, true, (-1.0f)))), 0.0f, Padding(begin = 8.0f, end = 8.0f), E_LayoutAlignment.Stretch) }
        p_tooltip_popup_overlay_0_22_empty_24_layoutinfo_v.bind { box_layout_info_ortho(listOf<LayoutItemInfo>(LayoutItemInfo(constraint = i_styledtext_25.layoutInfo(ctx, false, (-1.0f)))), Padding(begin = 8.0f, end = 8.0f)) }
        i_tooltip_popup_overlay_0_22.height.bind { ((LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f) + p_tooltip_popup_overlay_0_22_empty_24_layoutinfo_v.value) + LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f)).preferred }
        p_tooltip_popup_overlay_0_22_tooltip_popup_overlay_0_content_23_width.bind { i_tooltip_popup_overlay_0_22.width.value }
        i_tooltip_popup_overlay_0_22.width.bind { ((LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f) + p_tooltip_popup_overlay_0_22_empty_24_layoutinfo_h.value) + LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f)).preferred }
        p_tooltip_popup_overlay_0_22_x.bind { parent.i_tooltip_popup_overlay_0_area_21.mouse_x.value }
        p_tooltip_popup_overlay_0_22_y.bind { (parent.i_tooltip_popup_overlay_0_area_21.mouse_y.value + 8.0f) }
        i_tooltip_popup_overlay_0_content_23.background.bind { SolidColor((if ((g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark)) Color(0xFFE6E0E9) else Color(0xFF322F35))) }
        i_tooltip_popup_overlay_0_content_23.border_radius.init(4.0f)
        i_styledtext_25.default_color.bind { SolidColor((if ((g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark)) Color(0xFF322F35) else Color(0xFFF5EFF7))) }
        i_styledtext_25.height.bind { ((i_tooltip_popup_overlay_0_22.height.value - 8.0f) - 8.0f) }
        i_styledtext_25.link_color.init(Color(0xFF0000FF))
        i_styledtext_25.selection_background_color.bind { SolidColor((if ((g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark)) Color(0x66D0BCFF) else Color(0x666750A4))).color() }
        i_styledtext_25.selection_foreground_color.bind { SolidColor((if ((g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark)) Color(0xFFE6E0E9) else Color(0xFF1D1B20))).color() }
        i_styledtext_25.text.init(bf_StringToStyledText(""))
        i_styledtext_25.width.bind { p_tooltip_popup_overlay_0_22_empty_24_layout_cache.value.getOrElse(1) { 0f } }
        s_fullnametip_26.p_root_1_text.bind { parent.parent.parent.p_item_10_entry.value.title }
        s_fullnametip_26.p_root_1_x.bind { ((i_tooltip_popup_overlay_0_22.width.value - s_fullnametip_26.p_root_1_width.value) / 2.0f) }
        s_fullnametip_26.p_root_1_y.bind { ((i_tooltip_popup_overlay_0_22.height.value - (s_fullnametip_26.p_root_1_label_2_implicit_layoutinfo_v.value.preferred + 16.0f)) / 2.0f) }
    }
    init { init0() }
    override fun w(i: Int): Float = when (i) { 0 -> i_tooltip_popup_overlay_0_22.width.value; 1 -> i_tooltip_popup_overlay_0_22.width.value; 2 -> p_tooltip_popup_overlay_0_22_empty_24_layout_cache.value.getOrElse(1) { 0f }; 3 -> s_fullnametip_26.p_root_1_width.value; else -> 0f }
    override fun h(i: Int): Float = when (i) { 0 -> i_tooltip_popup_overlay_0_22.height.value; 1 -> i_tooltip_popup_overlay_0_22.height.value; 2 -> ((i_tooltip_popup_overlay_0_22.height.value - 8.0f) - 8.0f); 3 -> (s_fullnametip_26.p_root_1_label_2_implicit_layoutinfo_v.value.preferred + 16.0f); else -> 0f }
    override fun x(i: Int): Float = when (i) { 2 -> p_tooltip_popup_overlay_0_22_empty_24_layout_cache.value.getOrElse(0) { 0f }; 3 -> s_fullnametip_26.p_root_1_x.value; else -> 0f }
    override fun y(i: Int): Float = when (i) { 2 -> 8.0f; 3 -> s_fullnametip_26.p_root_1_y.value; else -> 0f }
    override fun acc(i: Int): Acc? = when (i) { else -> null }
    override fun layoutInfo(horizontal: Boolean): LayoutInfo = if (horizontal) run { val layout_info = (LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 0.0f) + ((LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f) + p_tooltip_popup_overlay_0_22_empty_24_layoutinfo_h.value) + LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f))); LayoutInfo(max = i_tooltip_popup_overlay_0_22.width.value, max_percent = layout_info.max_percent, min = i_tooltip_popup_overlay_0_22.width.value, min_percent = layout_info.min_percent, preferred = layout_info.preferred, stretch = layout_info.stretch) } else run { val layout_info = (LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 0.0f) + ((LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f) + p_tooltip_popup_overlay_0_22_empty_24_layoutinfo_v.value) + LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f))); LayoutInfo(max = i_tooltip_popup_overlay_0_22.height.value, max_percent = layout_info.max_percent, min = i_tooltip_popup_overlay_0_22.height.value, min_percent = layout_info.min_percent, preferred = layout_info.preferred, stretch = layout_info.stretch) }
    override fun start(r: Running) { s_fullnametip_26.start(r);  }
    override val tree: Node by lazy { Node(i_tooltip_popup_overlay_0_22, At(this, 0))(Node(i_tooltip_popup_overlay_0_content_23, At(this, 1))(Node(i_styledtext_25, At(this, 2))(), Node(s_fullnametip_26.i_root_1, At(s_fullnametip_26, 0), At(this, 3))(Node(s_fullnametip_26.i_label_2, At(s_fullnametip_26, 1))()))) }
}

class C_TrackListPane_root_1_item_10_empty_19_tooltip_popup_overlay_0_area_21(val parent: C_TrackListPane_root_1_item_10_empty_19) : Sub() {
    val g: Globals get() = parent.g
    val ctx: SlintContext get() = g.ctx
    val i_tooltip_popup_overlay_0_area_21 = TooltipArea()
    val pop0: Popup<C_TrackListPane_root_1_item_10_empty_19_tooltip_popup_overlay_0_area_21_tooltip_popup_overlay_0_22> = Popup({ C_TrackListPane_root_1_item_10_empty_19_tooltip_popup_overlay_0_area_21_tooltip_popup_overlay_0_22(this) }, true) { with(it) { LogicalPosition(x = p_tooltip_popup_overlay_0_22_x.value, y = p_tooltip_popup_overlay_0_22_y.value) } }
    private fun init0() {
        i_tooltip_popup_overlay_0_area_21.delay.init(500.0f)
        i_tooltip_popup_overlay_0_area_21.hide.f = {  pop0.close(ctx); Unit }
        i_tooltip_popup_overlay_0_area_21.offset.init(8.0f)
        i_tooltip_popup_overlay_0_area_21.show.f = {  pop0.show(ctx, E_PopupClosePolicy.NoAutoClose, i_tooltip_popup_overlay_0_area_21); Unit }
    }
    init { init0() }
    override fun w(i: Int): Float = when (i) { 0 -> ((parent.parent.parent.p_root_1_width.value - 16.0f) - 16.0f); else -> 0f }
    override fun h(i: Int): Float = when (i) { 0 -> parent.i_title_text_20.height.value; else -> 0f }
    override fun acc(i: Int): Acc? = when (i) { else -> null }
    override fun layoutInfo(horizontal: Boolean): LayoutInfo = if (horizontal) LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 0.0f) else LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 0.0f)
    override fun start(r: Running) {  }
    override val tree: Node by lazy { Node(i_tooltip_popup_overlay_0_area_21, At(this, 0))() }
}

class C_TrackListPane_root_1_item_10_empty_19_supporting_text_28(val parent: C_TrackListPane_root_1_item_10_empty_19) : Sub() {
    val g: Globals get() = parent.g
    val ctx: SlintContext get() = g.ctx
    val i_supporting_text_28 = ComplexText()
    private fun init0() {
        i_supporting_text_28.color.bind { SolidColor((if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFFC5C6D0) else Color(0xFF585A65))) }
        i_supporting_text_28.font_size.bind { g.g_Theme_5.p_body_small.value }
        i_supporting_text_28.height.bind { ((g.g_Theme_5.p_body_small.value * 4.0f) / 3.0f) }
        i_supporting_text_28.line_height_factor.init(1.0f)
        i_supporting_text_28.overflow.init(E_TextOverflow.Elide)
        i_supporting_text_28.text.bind { parent.parent.p_item_10_entry.value.supporting }
        i_supporting_text_28.vertical_alignment.init(E_TextVerticalAlignment.Center)
        i_supporting_text_28.width.bind { ((parent.parent.parent.p_root_1_width.value - 16.0f) - 16.0f) }
        i_supporting_text_28.wrap.init(E_TextWrap.NoWrap)
    }
    init { init0() }
    override fun w(i: Int): Float = when (i) { 0 -> ((parent.parent.parent.p_root_1_width.value - 16.0f) - 16.0f); else -> 0f }
    override fun h(i: Int): Float = when (i) { 0 -> ((g.g_Theme_5.p_body_small.value * 4.0f) / 3.0f); else -> 0f }
    override fun x(i: Int): Float = when (i) { 0 -> 16.0f; else -> 0f }
    override fun y(i: Int): Float = when (i) { 0 -> cached(parent.p_empty_19_layout_cache.value, 2, 0.0f.toInt(), 2); else -> 0f }
    override fun acc(i: Int): Acc? = when (i) { else -> null }
    override fun layoutInfo(horizontal: Boolean): LayoutInfo = if (horizontal) i_supporting_text_28.layoutInfo(ctx, true, (-1.0f)) else run { val layout_info = i_supporting_text_28.layoutInfo(ctx, false, (-1.0f)); LayoutInfo(max = ((g.g_Theme_5.p_body_small.value * 4.0f) / 3.0f), max_percent = layout_info.max_percent, min = ((g.g_Theme_5.p_body_small.value * 4.0f) / 3.0f), min_percent = layout_info.min_percent, preferred = layout_info.preferred, stretch = layout_info.stretch) }
    override fun heightInfoAt(cross_width: Float): LayoutInfo = run { val layout_info = i_supporting_text_28.layoutInfo(ctx, false, cross_width); LayoutInfo(max = ((g.g_Theme_5.p_body_small.value * 4.0f) / 3.0f), max_percent = layout_info.max_percent, min = ((g.g_Theme_5.p_body_small.value * 4.0f) / 3.0f), min_percent = layout_info.min_percent, preferred = layout_info.preferred, stretch = layout_info.stretch) }
    override fun start(r: Running) {  }
    override val tree: Node by lazy { Node(i_supporting_text_28, At(this, 0))() }
}

class C_TrackListPane_root_1_item_10_empty_19(val parent: C_TrackListPane_root_1_item_10) : Sub() {
    val g: Globals get() = parent.g
    val ctx: SlintContext get() = g.ctx
    val p_empty_19_layout_cache = Prop<FloatArray>(FloatArray(0))
    val p_empty_19_layoutinfo_h = Prop<LayoutInfo>(LayoutInfo())
    val p_empty_19_padding_top = Prop<Float>(0f)
    val p_empty_19_title_text_20_implicit_layoutinfo_h = Prop<LayoutInfo>(LayoutInfo())
    val i_empty_19 = Empty()
    val i_title_text_20 = ComplexText()
    val r0: Rep<Unit, C_TrackListPane_root_1_item_10_empty_19_tooltip_popup_overlay_0_area_21> = Rep.on({ (p_empty_19_title_text_20_implicit_layoutinfo_h.value.preferred > ((parent.parent.p_root_1_width.value - 16.0f) - 16.0f)) }) { C_TrackListPane_root_1_item_10_empty_19_tooltip_popup_overlay_0_area_21(this) }
    val r1: Rep<Unit, C_TrackListPane_root_1_item_10_empty_19_supporting_text_28> = Rep.on({ (parent.p_item_10_entry.value.supporting != "") }) { C_TrackListPane_root_1_item_10_empty_19_supporting_text_28(this) }
    fun f_layoutinfo_v_with_constraint(a0: Float): LayoutInfo { return run { val cells = ArrayList<LayoutItemInfo>(); val ri = ArrayList<Int>(); val rs = ArrayList<Int>(); val cs = ((a0 - 16.0f) - 16.0f); cells.add(LayoutItemInfo(constraint = run { val layout_info = i_title_text_20.layoutInfo(ctx, false, ((a0 - 16.0f) - 16.0f)); LayoutInfo(max = i_title_text_20.height.value, max_percent = layout_info.max_percent, min = i_title_text_20.height.value, min_percent = layout_info.min_percent, preferred = layout_info.preferred, stretch = layout_info.stretch) })); ri.add(cells.size); ri.add(r1.size); for (x in r1.instances) cells.add(x.itemInfo(false, cs)); box_layout_info(cells, 2.0f, Padding(begin = p_empty_19_padding_top.value, end = 0.0f), E_LayoutAlignment.Stretch) } }
    private fun init0() {
        p_empty_19_layout_cache.bind { run { val cells = ArrayList<LayoutItemInfo>(); val ri = ArrayList<Int>(); val rs = ArrayList<Int>(); val cs = ((parent.p_item_10_width.value - 16.0f) - 16.0f); cells.add(LayoutItemInfo(constraint = run { val layout_info = i_title_text_20.layoutInfo(ctx, false, (-1.0f)); LayoutInfo(max = i_title_text_20.height.value, max_percent = layout_info.max_percent, min = i_title_text_20.height.value, min_percent = layout_info.min_percent, preferred = layout_info.preferred, stretch = layout_info.stretch) })); ri.add(cells.size); ri.add(r1.size); for (x in r1.instances) cells.add(x.itemInfo(false, cs)); val repeated_indices = ri; solve_box_layout(BoxLayoutData(alignment = E_LayoutAlignment.Stretch, cells = cells, padding = Padding(begin = p_empty_19_padding_top.value, end = 0.0f), size = parent.p_item_10_height.value, spacing = 2.0f), repeated_indices) } }
        p_empty_19_layoutinfo_h.bind { run { val cells = ArrayList<LayoutItemInfo>(); val ri = ArrayList<Int>(); val rs = ArrayList<Int>(); cells.add(LayoutItemInfo(constraint = p_empty_19_title_text_20_implicit_layoutinfo_h.value)); ri.add(cells.size); ri.add(r1.size); for (x in r1.instances) cells.add(x.itemInfo(true)); box_layout_info_ortho(cells, Padding(begin = 16.0f, end = 16.0f)) } }
        p_empty_19_padding_top.bind { (if ((parent.p_item_10_entry.value.supporting == "")) maxOf(0.0f, ((parent.parent.p_root_1_row_min_height.value - g.g_TextSize_7.f_line_height(parent.parent.p_root_1_title_size.value)) / 2.0f)) else 12.0f) }
        p_empty_19_title_text_20_implicit_layoutinfo_h.bind { i_title_text_20.layoutInfo(ctx, true, (-1.0f)) }
        i_title_text_20.color.bind { SolidColor((if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFFE4E5F0) else Color(0xFF30323B))) }
        i_title_text_20.font_size.bind { parent.parent.p_root_1_title_size.value }
        i_title_text_20.font_weight.bind { (if (parent.p_item_10_entry.value.current) 700.0f else 400.0f).toInt() }
        i_title_text_20.height.bind { (g.g_TextSize_7.f_line_height(parent.parent.p_root_1_title_size.value) * maxOf(1.0f, parent.p_item_10_entry.value.title_lines.toFloat())) }
        i_title_text_20.line_height_factor.init(1.0f)
        i_title_text_20.max_lines.init(2)
        i_title_text_20.overflow.init(E_TextOverflow.Elide)
        i_title_text_20.text.bind { parent.p_item_10_entry.value.title }
        i_title_text_20.vertical_alignment.init(E_TextVerticalAlignment.Center)
        i_title_text_20.width.bind { ((parent.parent.p_root_1_width.value - 16.0f) - 16.0f) }
        i_title_text_20.wrap.init(E_TextWrap.WordWrap)
    }
    init { init0() }
    override fun w(i: Int): Float = when (i) { 0 -> parent.parent.p_root_1_width.value; 1 -> ((parent.parent.p_root_1_width.value - 16.0f) - 16.0f); else -> 0f }
    override fun h(i: Int): Float = when (i) { 0 -> parent.p_item_10_height.value; 1 -> i_title_text_20.height.value; else -> 0f }
    override fun x(i: Int): Float = when (i) { 1 -> 16.0f; else -> 0f }
    override fun y(i: Int): Float = when (i) { 1 -> p_empty_19_layout_cache.value.getOrElse(0) { 0f }; else -> 0f }
    override fun acc(i: Int): Acc? = when (i) { else -> null }
    override fun layoutInfo(horizontal: Boolean): LayoutInfo = if (horizontal) p_empty_19_layoutinfo_h.value else run { val root_preferred_width = run { val layout_info_h = p_empty_19_layoutinfo_h.value; maxOf(minOf(layout_info_h.preferred, layout_info_h.max), layout_info_h.min) }; val root_measure_width = (if ((parent.parent.p_root_1_width.value > 0.0f)) parent.parent.p_root_1_width.value else root_preferred_width); val layout_info_v_at_width = f_layoutinfo_v_with_constraint(root_measure_width); val layout_info_v_at_preferred_width = (if (near(root_measure_width, root_preferred_width)) layout_info_v_at_width else f_layoutinfo_v_with_constraint(root_preferred_width)); LayoutInfo(max = layout_info_v_at_width.max, max_percent = layout_info_v_at_width.max_percent, min = layout_info_v_at_width.min, min_percent = layout_info_v_at_width.min_percent, preferred = layout_info_v_at_preferred_width.preferred, stretch = layout_info_v_at_width.stretch) }
    override fun start(r: Running) {  }
    override val tree: Node by lazy { Node(i_empty_19, At(this, 0))(Node(i_title_text_20, At(this, 1))(r0), r1) }
}

class C_TrackListPane_root_1_item_10_empty_31_tooltip_popup_overlay_1_area_33_tooltip_popup_overlay_1_34(val parent: C_TrackListPane_root_1_item_10_empty_31_tooltip_popup_overlay_1_area_33) : Sub() {
    val g: Globals get() = parent.g
    val ctx: SlintContext get() = g.ctx
    val p_tooltip_popup_overlay_1_34_empty_36_layout_cache = Prop<FloatArray>(FloatArray(0))
    val p_tooltip_popup_overlay_1_34_empty_36_layoutinfo_h = Prop<LayoutInfo>(LayoutInfo())
    val p_tooltip_popup_overlay_1_34_empty_36_layoutinfo_v = Prop<LayoutInfo>(LayoutInfo())
    val p_tooltip_popup_overlay_1_34_tooltip_popup_overlay_1_content_35_width = Prop<Float>(0f)
    val p_tooltip_popup_overlay_1_34_x = Prop<Float>(0f)
    val p_tooltip_popup_overlay_1_34_y = Prop<Float>(0f)
    val i_tooltip_popup_overlay_1_34 = WindowItem()
    val i_tooltip_popup_overlay_1_content_35 = BasicBorderRectangle()
    val i_styledtext_37 = StyledTextItem()
    val s_fullnametip_38 = C_FullNameTip_root_1(g)
    private fun init0() {
        p_tooltip_popup_overlay_1_34_empty_36_layout_cache.bind { solve_box_layout(BoxLayoutData(alignment = E_LayoutAlignment.Stretch, cells = listOf<LayoutItemInfo>(LayoutItemInfo(constraint = i_styledtext_37.layoutInfo(ctx, true, (-1.0f)))), padding = Padding(begin = 8.0f, end = 8.0f), size = p_tooltip_popup_overlay_1_34_tooltip_popup_overlay_1_content_35_width.value, spacing = 0.0f), listOf<Int>()) }
        p_tooltip_popup_overlay_1_34_empty_36_layoutinfo_h.bind { box_layout_info(listOf<LayoutItemInfo>(LayoutItemInfo(constraint = i_styledtext_37.layoutInfo(ctx, true, (-1.0f)))), 0.0f, Padding(begin = 8.0f, end = 8.0f), E_LayoutAlignment.Stretch) }
        p_tooltip_popup_overlay_1_34_empty_36_layoutinfo_v.bind { box_layout_info_ortho(listOf<LayoutItemInfo>(LayoutItemInfo(constraint = i_styledtext_37.layoutInfo(ctx, false, (-1.0f)))), Padding(begin = 8.0f, end = 8.0f)) }
        i_tooltip_popup_overlay_1_34.height.bind { ((LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f) + p_tooltip_popup_overlay_1_34_empty_36_layoutinfo_v.value) + LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f)).preferred }
        p_tooltip_popup_overlay_1_34_tooltip_popup_overlay_1_content_35_width.bind { i_tooltip_popup_overlay_1_34.width.value }
        i_tooltip_popup_overlay_1_34.width.bind { ((LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f) + p_tooltip_popup_overlay_1_34_empty_36_layoutinfo_h.value) + LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f)).preferred }
        p_tooltip_popup_overlay_1_34_x.bind { parent.i_tooltip_popup_overlay_1_area_33.mouse_x.value }
        p_tooltip_popup_overlay_1_34_y.bind { (parent.i_tooltip_popup_overlay_1_area_33.mouse_y.value + 8.0f) }
        i_tooltip_popup_overlay_1_content_35.background.bind { SolidColor((if ((g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark)) Color(0xFFE6E0E9) else Color(0xFF322F35))) }
        i_tooltip_popup_overlay_1_content_35.border_radius.init(4.0f)
        i_styledtext_37.default_color.bind { SolidColor((if ((g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark)) Color(0xFF322F35) else Color(0xFFF5EFF7))) }
        i_styledtext_37.height.bind { ((i_tooltip_popup_overlay_1_34.height.value - 8.0f) - 8.0f) }
        i_styledtext_37.link_color.init(Color(0xFF0000FF))
        i_styledtext_37.selection_background_color.bind { SolidColor((if ((g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark)) Color(0x66D0BCFF) else Color(0x666750A4))).color() }
        i_styledtext_37.selection_foreground_color.bind { SolidColor((if ((g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark)) Color(0xFFE6E0E9) else Color(0xFF1D1B20))).color() }
        i_styledtext_37.text.init(bf_StringToStyledText(""))
        i_styledtext_37.width.bind { p_tooltip_popup_overlay_1_34_empty_36_layout_cache.value.getOrElse(1) { 0f } }
        s_fullnametip_38.p_root_1_text.bind { parent.parent.parent.p_item_10_entry.value.title }
        s_fullnametip_38.p_root_1_x.bind { ((i_tooltip_popup_overlay_1_34.width.value - s_fullnametip_38.p_root_1_width.value) / 2.0f) }
        s_fullnametip_38.p_root_1_y.bind { ((i_tooltip_popup_overlay_1_34.height.value - (s_fullnametip_38.p_root_1_label_2_implicit_layoutinfo_v.value.preferred + 16.0f)) / 2.0f) }
    }
    init { init0() }
    override fun w(i: Int): Float = when (i) { 0 -> i_tooltip_popup_overlay_1_34.width.value; 1 -> i_tooltip_popup_overlay_1_34.width.value; 2 -> p_tooltip_popup_overlay_1_34_empty_36_layout_cache.value.getOrElse(1) { 0f }; 3 -> s_fullnametip_38.p_root_1_width.value; else -> 0f }
    override fun h(i: Int): Float = when (i) { 0 -> i_tooltip_popup_overlay_1_34.height.value; 1 -> i_tooltip_popup_overlay_1_34.height.value; 2 -> ((i_tooltip_popup_overlay_1_34.height.value - 8.0f) - 8.0f); 3 -> (s_fullnametip_38.p_root_1_label_2_implicit_layoutinfo_v.value.preferred + 16.0f); else -> 0f }
    override fun x(i: Int): Float = when (i) { 2 -> p_tooltip_popup_overlay_1_34_empty_36_layout_cache.value.getOrElse(0) { 0f }; 3 -> s_fullnametip_38.p_root_1_x.value; else -> 0f }
    override fun y(i: Int): Float = when (i) { 2 -> 8.0f; 3 -> s_fullnametip_38.p_root_1_y.value; else -> 0f }
    override fun acc(i: Int): Acc? = when (i) { else -> null }
    override fun layoutInfo(horizontal: Boolean): LayoutInfo = if (horizontal) run { val layout_info = (LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 0.0f) + ((LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f) + p_tooltip_popup_overlay_1_34_empty_36_layoutinfo_h.value) + LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f))); LayoutInfo(max = i_tooltip_popup_overlay_1_34.width.value, max_percent = layout_info.max_percent, min = i_tooltip_popup_overlay_1_34.width.value, min_percent = layout_info.min_percent, preferred = layout_info.preferred, stretch = layout_info.stretch) } else run { val layout_info = (LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 0.0f) + ((LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f) + p_tooltip_popup_overlay_1_34_empty_36_layoutinfo_v.value) + LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f))); LayoutInfo(max = i_tooltip_popup_overlay_1_34.height.value, max_percent = layout_info.max_percent, min = i_tooltip_popup_overlay_1_34.height.value, min_percent = layout_info.min_percent, preferred = layout_info.preferred, stretch = layout_info.stretch) }
    override fun start(r: Running) { s_fullnametip_38.start(r);  }
    override val tree: Node by lazy { Node(i_tooltip_popup_overlay_1_34, At(this, 0))(Node(i_tooltip_popup_overlay_1_content_35, At(this, 1))(Node(i_styledtext_37, At(this, 2))(), Node(s_fullnametip_38.i_root_1, At(s_fullnametip_38, 0), At(this, 3))(Node(s_fullnametip_38.i_label_2, At(s_fullnametip_38, 1))()))) }
}

class C_TrackListPane_root_1_item_10_empty_31_tooltip_popup_overlay_1_area_33(val parent: C_TrackListPane_root_1_item_10_empty_31) : Sub() {
    val g: Globals get() = parent.g
    val ctx: SlintContext get() = g.ctx
    val i_tooltip_popup_overlay_1_area_33 = TooltipArea()
    val pop0: Popup<C_TrackListPane_root_1_item_10_empty_31_tooltip_popup_overlay_1_area_33_tooltip_popup_overlay_1_34> = Popup({ C_TrackListPane_root_1_item_10_empty_31_tooltip_popup_overlay_1_area_33_tooltip_popup_overlay_1_34(this) }, true) { with(it) { LogicalPosition(x = p_tooltip_popup_overlay_1_34_x.value, y = p_tooltip_popup_overlay_1_34_y.value) } }
    private fun init0() {
        i_tooltip_popup_overlay_1_area_33.delay.init(500.0f)
        i_tooltip_popup_overlay_1_area_33.hide.f = {  pop0.close(ctx); Unit }
        i_tooltip_popup_overlay_1_area_33.offset.init(8.0f)
        i_tooltip_popup_overlay_1_area_33.show.f = {  pop0.show(ctx, E_PopupClosePolicy.NoAutoClose, i_tooltip_popup_overlay_1_area_33); Unit }
    }
    init { init0() }
    override fun w(i: Int): Float = when (i) { 0 -> ((parent.parent.parent.p_root_1_width.value - 16.0f) - 16.0f); else -> 0f }
    override fun h(i: Int): Float = when (i) { 0 -> ((g.g_Theme_5.p_label_large.value * 10.0f) / 7.0f); else -> 0f }
    override fun acc(i: Int): Acc? = when (i) { else -> null }
    override fun layoutInfo(horizontal: Boolean): LayoutInfo = if (horizontal) LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 0.0f) else LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 0.0f)
    override fun start(r: Running) {  }
    override val tree: Node by lazy { Node(i_tooltip_popup_overlay_1_area_33, At(this, 0))() }
}

class C_TrackListPane_root_1_item_10_empty_31(val parent: C_TrackListPane_root_1_item_10) : Sub() {
    val g: Globals get() = parent.g
    val ctx: SlintContext get() = g.ctx
    val p_empty_31_header_text_32_implicit_layoutinfo_h = Prop<LayoutInfo>(LayoutInfo())
    val p_empty_31_layout_cache = Prop<FloatArray>(FloatArray(0))
    val p_empty_31_layoutinfo_h = Prop<LayoutInfo>(LayoutInfo())
    val i_empty_31 = Empty()
    val i_header_text_32 = ComplexText()
    val i_text_40 = ComplexText()
    val r0: Rep<Unit, C_TrackListPane_root_1_item_10_empty_31_tooltip_popup_overlay_1_area_33> = Rep.on({ (p_empty_31_header_text_32_implicit_layoutinfo_h.value.preferred > ((parent.parent.p_root_1_width.value - 16.0f) - 16.0f)) }) { C_TrackListPane_root_1_item_10_empty_31_tooltip_popup_overlay_1_area_33(this) }
    fun f_layoutinfo_v_with_constraint(a0: Float): LayoutInfo { return box_layout_info(listOf<LayoutItemInfo>(LayoutItemInfo(constraint = run { val layout_info = i_header_text_32.layoutInfo(ctx, false, ((a0 - 16.0f) - 16.0f)); LayoutInfo(max = ((g.g_Theme_5.p_label_large.value * 10.0f) / 7.0f), max_percent = layout_info.max_percent, min = ((g.g_Theme_5.p_label_large.value * 10.0f) / 7.0f), min_percent = layout_info.min_percent, preferred = layout_info.preferred, stretch = layout_info.stretch) }), LayoutItemInfo(constraint = run { val layout_info = i_text_40.layoutInfo(ctx, false, ((a0 - 16.0f) - 16.0f)); LayoutInfo(max = ((g.g_Theme_5.p_body_small.value * 4.0f) / 3.0f), max_percent = layout_info.max_percent, min = ((g.g_Theme_5.p_body_small.value * 4.0f) / 3.0f), min_percent = layout_info.min_percent, preferred = layout_info.preferred, stretch = layout_info.stretch) })), 2.0f, Padding(begin = 16.0f, end = 0.0f), E_LayoutAlignment.Stretch) }
    private fun init0() {
        p_empty_31_header_text_32_implicit_layoutinfo_h.bind { i_header_text_32.layoutInfo(ctx, true, (-1.0f)) }
        p_empty_31_layout_cache.bind { solve_box_layout(BoxLayoutData(alignment = E_LayoutAlignment.Stretch, cells = listOf<LayoutItemInfo>(LayoutItemInfo(constraint = run { val layout_info = i_header_text_32.layoutInfo(ctx, false, (-1.0f)); LayoutInfo(max = parent.parent.p_root_1_label_line.value, max_percent = layout_info.max_percent, min = parent.parent.p_root_1_label_line.value, min_percent = layout_info.min_percent, preferred = layout_info.preferred, stretch = layout_info.stretch) }), LayoutItemInfo(constraint = run { val layout_info = i_text_40.layoutInfo(ctx, false, (-1.0f)); LayoutInfo(max = parent.parent.p_root_1_small_line.value, max_percent = layout_info.max_percent, min = parent.parent.p_root_1_small_line.value, min_percent = layout_info.min_percent, preferred = layout_info.preferred, stretch = layout_info.stretch) })), padding = Padding(begin = 16.0f, end = 0.0f), size = parent.p_item_10_height.value, spacing = 2.0f), listOf<Int>()) }
        p_empty_31_layoutinfo_h.bind { box_layout_info_ortho(listOf<LayoutItemInfo>(LayoutItemInfo(constraint = p_empty_31_header_text_32_implicit_layoutinfo_h.value), LayoutItemInfo(constraint = i_text_40.layoutInfo(ctx, true, (-1.0f)))), Padding(begin = 16.0f, end = 16.0f)) }
        i_header_text_32.color.bind { SolidColor((if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFFBAC5EE) else Color(0xFF455481))) }
        i_header_text_32.font_size.bind { g.g_Theme_5.p_label_large.value }
        i_header_text_32.font_weight.init(500)
        i_header_text_32.height.bind { ((g.g_Theme_5.p_label_large.value * 10.0f) / 7.0f) }
        i_header_text_32.line_height_factor.init(1.0f)
        i_header_text_32.overflow.init(E_TextOverflow.Elide)
        i_header_text_32.text.bind { parent.p_item_10_entry.value.title }
        i_header_text_32.vertical_alignment.init(E_TextVerticalAlignment.Center)
        i_header_text_32.width.bind { ((parent.parent.p_root_1_width.value - 16.0f) - 16.0f) }
        i_header_text_32.wrap.init(E_TextWrap.NoWrap)
        i_text_40.color.bind { SolidColor((if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFFC5C6D0) else Color(0xFF585A65))) }
        i_text_40.font_size.bind { g.g_Theme_5.p_body_small.value }
        i_text_40.height.bind { ((g.g_Theme_5.p_body_small.value * 4.0f) / 3.0f) }
        i_text_40.line_height_factor.init(1.0f)
        i_text_40.overflow.init(E_TextOverflow.Elide)
        i_text_40.text.bind { parent.p_item_10_entry.value.supporting }
        i_text_40.vertical_alignment.init(E_TextVerticalAlignment.Center)
        i_text_40.width.bind { ((parent.parent.p_root_1_width.value - 16.0f) - 16.0f) }
        i_text_40.wrap.init(E_TextWrap.NoWrap)
    }
    init { init0() }
    override fun w(i: Int): Float = when (i) { 0 -> parent.parent.p_root_1_width.value; 1 -> ((parent.parent.p_root_1_width.value - 16.0f) - 16.0f); 2 -> ((parent.parent.p_root_1_width.value - 16.0f) - 16.0f); else -> 0f }
    override fun h(i: Int): Float = when (i) { 0 -> parent.p_item_10_height.value; 1 -> ((g.g_Theme_5.p_label_large.value * 10.0f) / 7.0f); 2 -> ((g.g_Theme_5.p_body_small.value * 4.0f) / 3.0f); else -> 0f }
    override fun x(i: Int): Float = when (i) { 1 -> 16.0f; 2 -> 16.0f; else -> 0f }
    override fun y(i: Int): Float = when (i) { 1 -> p_empty_31_layout_cache.value.getOrElse(0) { 0f }; 2 -> p_empty_31_layout_cache.value.getOrElse(2) { 0f }; else -> 0f }
    private fun acc1() = Acc(label = { parent.p_item_10_entry.value.title }, role = { E_AccessibleRole.Text })
    override fun acc(i: Int): Acc? = when (i) { 1 -> acc1(); else -> null }
    override fun layoutInfo(horizontal: Boolean): LayoutInfo = if (horizontal) p_empty_31_layoutinfo_h.value else run { val root_preferred_width = run { val layout_info_h = p_empty_31_layoutinfo_h.value; maxOf(minOf(layout_info_h.preferred, layout_info_h.max), layout_info_h.min) }; val root_measure_width = (if ((parent.parent.p_root_1_width.value > 0.0f)) parent.parent.p_root_1_width.value else root_preferred_width); val layout_info_v_at_width = f_layoutinfo_v_with_constraint(root_measure_width); val layout_info_v_at_preferred_width = (if (near(root_measure_width, root_preferred_width)) layout_info_v_at_width else f_layoutinfo_v_with_constraint(root_preferred_width)); LayoutInfo(max = layout_info_v_at_width.max, max_percent = layout_info_v_at_width.max_percent, min = layout_info_v_at_width.min, min_percent = layout_info_v_at_width.min_percent, preferred = layout_info_v_at_preferred_width.preferred, stretch = layout_info_v_at_width.stretch) }
    override fun start(r: Running) {  }
    override val tree: Node by lazy { Node(i_empty_31, At(this, 0))(Node(i_header_text_32, At(this, 1))(r0), Node(i_text_40, At(this, 2))()) }
}

class C_TrackListPane_root_1_item_10(val parent: C_TrackListPane_root_1) : Sub() {
    val g: Globals get() = parent.g
    val ctx: SlintContext get() = g.ctx
    val p_model_data = Prop<Int>(0)
    val p_model_index = Prop<Int>(0)
    val p_item_10_entry = Prop<S_TrackListRow>(S_TrackListRow())
    val p_item_10_height = Prop<Float>(0f)
    val p_item_10_width = Prop<Float>(0f)
    val i_item_10 = Rectangle()
    val s_focusring_18 = C_FocusRing_root_1(g)
    val r0: Rep<Unit, C_TrackListPane_root_1_item_10_rectangle_11> = Rep.on({ near(p_item_10_entry.value.kind.toFloat(), 0.0f) }) { C_TrackListPane_root_1_item_10_rectangle_11(this) }
    val r1: Rep<Unit, C_TrackListPane_root_1_item_10_current_bar_16> = Rep.on({ run { val tmp_item_10_entry = p_item_10_entry.value; (near(tmp_item_10_entry.kind.toFloat(), 0.0f) && tmp_item_10_entry.current) } }) { C_TrackListPane_root_1_item_10_current_bar_16(this) }
    val r2: Rep<Unit, C_TrackListPane_root_1_item_10_empty_19> = Rep.on({ near(p_item_10_entry.value.kind.toFloat(), 0.0f) }) { C_TrackListPane_root_1_item_10_empty_19(this) }
    val r3: Rep<Unit, C_TrackListPane_root_1_item_10_empty_31> = Rep.on({ near(p_item_10_entry.value.kind.toFloat(), 1.0f) }) { C_TrackListPane_root_1_item_10_empty_31(this) }
    private fun init0() {
        i_item_10.background.bind { run { val tmp_item_10_entry = p_item_10_entry.value; SolidColor((if ((near(tmp_item_10_entry.kind.toFloat(), 0.0f) && tmp_item_10_entry.current)) (if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFF121318) else Color(0xFFF4F3FA)) else Color(0x00000000))) } }
        p_item_10_entry.bind { parent.p_root_1_rows.value.at((parent.p_root_1_first_row.value.toFloat() + p_model_data.value.toFloat()).toInt()) { S_TrackListRow() } }
        p_item_10_height.bind { parent.f_height_of(p_item_10_entry.value) }
        p_item_10_width.bind { parent.p_root_1_width.value }
        s_focusring_18.p_root_1_active.bind { run { val tmp_item_10_entry = p_item_10_entry.value; ((near(tmp_item_10_entry.kind.toFloat(), 0.0f) && (tmp_item_10_entry.index == parent.p_root_1_ring_index.value)) && (parent.i_list_stop_6.has_focus.value && g.g_Focus.p_ring_visible.value)) } }
        s_focusring_18.p_root_1_height.bind { p_item_10_height.value }
        s_focusring_18.p_root_1_inside.init(true)
        s_focusring_18.p_root_1_width.bind { parent.p_root_1_width.value }
    }
    init { init0() }
    override fun w(i: Int): Float = when (i) { 0 -> parent.p_root_1_width.value; 3 -> parent.p_root_1_width.value; else -> 0f }
    override fun h(i: Int): Float = when (i) { 0 -> p_item_10_height.value; 3 -> p_item_10_height.value; else -> 0f }
    override fun y(i: Int): Float = when (i) { 0 -> cached(parent.p_root_1_empty_9_layout_cache.value, 0, p_model_index.value, 2); else -> 0f }
    override fun acc(i: Int): Acc? = when (i) { else -> null }
    override fun layoutInfo(horizontal: Boolean): LayoutInfo = if (horizontal) LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f) else run { val layout_info = LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f); LayoutInfo(max = p_item_10_height.value, max_percent = layout_info.max_percent, min = p_item_10_height.value, min_percent = layout_info.min_percent, preferred = layout_info.preferred, stretch = layout_info.stretch) }
    override fun start(r: Running) { s_focusring_18.start(r);  }
    override val tree: Node by lazy { Node(i_item_10, At(this, 0))(r0, r1, Node(s_focusring_18.i_root_1, At(s_focusring_18, 0), At(this, 3))(Node(s_focusring_18.i_outer_ring_visibility_2, At(s_focusring_18, 1))(Node(s_focusring_18.i_outer_ring_3, At(s_focusring_18, 3))()), Node(s_focusring_18.i_ring_box_visibility_4, At(s_focusring_18, 2))(Node(s_focusring_18.i_ring_box_5, At(s_focusring_18, 4))())), r2, r3) }
}

class C_TrackListPane_root_1(val g: Globals) : Sub() {
    val ctx: SlintContext get() = g.ctx
    val p_root_1_absolute_position = Prop<LogicalPosition>(LogicalPosition())
    val p_root_1_active = Prop<Boolean>(false)
    val p_root_1_built_count = Prop<Int>(0)
    val p_root_1_empty_9_layout_cache = Prop<FloatArray>(FloatArray(0))
    val p_root_1_empty_9_y = Prop<Float>(0f)
    val p_root_1_first_row = Prop<Int>(0)
    val p_root_1_focus_tick = Prop<Int>(0)
    val p_root_1_height = Prop<Float>(0f)
    val p_root_1_label_52_implicit_layoutinfo_h = Prop<LayoutInfo>(LayoutInfo())
    val p_root_1_label_52_implicit_layoutinfo_v = Prop<LayoutInfo>(LayoutInfo())
    val p_root_1_label_line = Prop<Float>(0f)
    val p_root_1_list_stop_6_asked = Prop<Int>(0)
    val p_root_1_list_stop_6_number = Prop<Int>(0)
    val p_root_1_menu_tick = Prop<Int>(0)
    val p_root_1_optimized_fade_timer_4_interval = Prop<Float>(0f)
    val p_root_1_optimized_fade_timer_4_running = Prop<Boolean>(false)
    val p_root_1_optimized_focus_timer_3_interval = Prop<Float>(0f)
    val p_root_1_optimized_focus_timer_3_running = Prop<Boolean>(false)
    val p_root_1_optimized_restore_timer_2_interval = Prop<Float>(0f)
    val p_root_1_optimized_restore_timer_2_running = Prop<Boolean>(false)
    val p_root_1_pointer_focus = Prop<Boolean>(false)
    val p_root_1_rectangle_45_content_y = Prop<Float>(0f)
    val p_root_1_rectangle_45_drag_thumb_top = Prop<Float>(0f)
    val p_root_1_rectangle_45_dragging = Prop<Boolean>(false)
    val p_root_1_rectangle_45_range = Prop<Float>(0f)
    val p_root_1_rectangle_45_recently_moved = Prop<Boolean>(false)
    val p_root_1_rectangle_45_scrollable = Prop<Boolean>(false)
    val p_root_1_rectangle_45_thumb_active = Prop<Boolean>(false)
    val p_root_1_rectangle_45_thumb_height = Prop<Float>(0f)
    val p_root_1_rectangle_45_thumb_top = Prop<Float>(0f)
    val p_root_1_rectangle_45_travel = Prop<Float>(0f)
    val p_root_1_restore_y = Prop<Float>(0f)
    val p_root_1_restoring = Prop<Boolean>(false)
    val p_root_1_ring_height = Prop<Float>(0f)
    val p_root_1_ring_index = Prop<Int>(0)
    val p_root_1_ring_offset = Prop<Float>(0f)
    val p_root_1_ring_place = Prop<Int>(0)
    val p_root_1_ring_tick = Prop<Int>(0)
    val p_root_1_row_min_height = Prop<Float>(0f)
    val p_root_1_row_two_line_height = Prop<Float>(0f)
    val p_root_1_rows = Prop<List<S_TrackListRow>>(emptyList())
    val p_root_1_scroll_tick = Prop<Int>(0)
    val p_root_1_small_line = Prop<Float>(0f)
    val p_root_1_thumb_48_thumb_width = Prop<Float>(0f)
    val p_root_1_thumb_48_width = Prop<Float>(0f)
    val p_root_1_thumb_48_x = Prop<Float>(0f)
    val p_root_1_title_size = Prop<Float>(0f)
    val p_root_1_wants_focus = Prop<Boolean>(false)
    val p_root_1_width = Prop<Float>(0f)
    val p_root_1_x = Prop<Float>(0f)
    val p_root_1_y = Prop<Float>(0f)
    val cb_root_1_focused = Cb<() -> Unit>()
    val cb_root_1_list_stop_6_accessible_action_default = Cb<() -> Unit>()
    val cb_root_1_list_stop_6_activated = Cb<() -> Unit>()
    val cb_root_1_list_stop_6_extra_key = Cb<(KeyEvent) -> Boolean>()
    val cb_root_1_list_stop_6_gained = Cb<(E_FocusReason) -> Unit>()
    val cb_root_1_list_stop_6_lost = Cb<(E_FocusReason) -> Unit>()
    val cb_root_1_open_menu = Cb<(Int, Float, Float) -> Unit>()
    val cb_root_1_optimized_fade_timer_4_triggered = Cb<() -> Unit>()
    val cb_root_1_optimized_focus_timer_3_triggered = Cb<() -> Unit>()
    val cb_root_1_optimized_restore_timer_2_triggered = Cb<() -> Unit>()
    val cb_root_1_page_rows = Cb<(Int) -> Unit>()
    val cb_root_1_play = Cb<(Int) -> Unit>()
    val cb_root_1_rectangle_45_scroll_to = Cb<(Float) -> Unit>()
    val i_root_1 = Rectangle()
    val i_root_clip_5 = Clip()
    val i_list_stop_6 = FocusScope()
    val i_flick_7 = Flickable()
    val i_flick_content_8 = Empty()
    val i_empty_9 = Empty()
    val i__Opacity_43 = Opacity()
    val i__visibility_44 = Clip()
    val i_rectangle_45 = Empty()
    val i__visibility_46 = Clip()
    val i_rectangle_47 = BasicBorderRectangle()
    val i_thumb_48 = BasicBorderRectangle()
    val i_zone_touch_49 = TouchArea()
    val i__visibility_50 = Clip()
    val i_rectangle_51 = BasicBorderRectangle()
    val i_label_52 = SimpleText()
    val r0: Rep<Int, C_TrackListPane_root_1_item_10> = Rep({ intModel(p_root_1_built_count.value) }) { i, m -> C_TrackListPane_root_1_item_10(this).apply { p_model_index.init(i); p_model_data.bind { m.at(i) { 0 } }; } }
    val t0 = Timer({ 48.0f }, { p_root_1_optimized_restore_timer_2_running.value }) { run { cb_root_1_optimized_restore_timer_2_triggered.f?.invoke(); Unit } }
    val t1 = Timer({ 16.0f }, { p_root_1_optimized_focus_timer_3_running.value }) { run { cb_root_1_optimized_focus_timer_3_triggered.f?.invoke(); Unit } }
    val t2 = Timer({ 800.0f }, { p_root_1_optimized_fade_timer_4_running.value }) { run { cb_root_1_optimized_fade_timer_4_triggered.f?.invoke(); Unit } }
    fun f_height_of(a0: S_TrackListRow): Float { return (if (near(a0.kind.toFloat(), 1.0f)) (((16.0f + ((g.g_Theme_5.p_label_large.value * 10.0f) / 7.0f)) + 2.0f) + ((g.g_Theme_5.p_body_small.value * 4.0f) / 3.0f)) else ((if ((a0.supporting == "")) p_root_1_row_min_height.value else p_root_1_row_two_line_height.value) + (if (near(a0.title_lines.toFloat(), 2.0f)) g.g_TextSize_7.f_line_height(p_root_1_title_size.value) else 0.0f))) }
    fun f_keep_row_visible(a0: Float, a1: Float): Unit { (if ((a0 < (-i_flick_7.content_y.value))) { i_flick_7.content_y.set(minOf(0.0f, (-a0))); Unit } else { (if (((a0 + a1) > ((-i_flick_7.content_y.value) + p_root_1_height.value))) { i_flick_7.content_y.set(minOf(0.0f, maxOf((p_root_1_height.value - i_flick_7.content_height.value), (p_root_1_height.value - (a0 + a1))))); Unit } else { Unit; Unit }); Unit }) }
    fun f_reveal(a0: Float): Unit { i_flick_7.content_y.set(maxOf(minOf(0.0f, (p_root_1_height.value - i_flick_7.content_height.value)), minOf(0.0f, (-a0)))) }
    private fun init0() {
        i__Opacity_43.opacity.anim = { PropertyAnimation(angle_interpolation = E_AngleInterpolation.Linear, delay = 0.0f.toInt(), direction = E_AnimationDirection.Normal, duration = 150.0f.toInt(), easing = LINEAR, enabled = (true && (!ctx.reducedMotion)), iteration_count = 1.0f) }
        i_thumb_48.background.anim = { PropertyAnimation(angle_interpolation = E_AngleInterpolation.Linear, delay = 0.0f.toInt(), direction = E_AnimationDirection.Normal, duration = 100.0f.toInt(), easing = LINEAR, enabled = (true && (!ctx.reducedMotion)), iteration_count = 1.0f) }
        p_root_1_absolute_position.bind { i_root_1.absolutePosition(ctx) }
        p_root_1_active.init(true)
        i_root_1.background.bind { SolidColor((if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFF000000) else Color(0xFFFFFFFF))) }
        p_root_1_built_count.bind { maxOf(0.0f, minOf((p_root_1_rows.value.size.toFloat() - p_root_1_first_row.value.toFloat()), (bf_Ceil((p_root_1_height.value / p_root_1_row_min_height.value)).toFloat() + 2.0f).toInt().toFloat())).toInt() }
        p_root_1_empty_9_layout_cache.bind { run { val cells = ArrayList<LayoutItemInfo>(); val ri = ArrayList<Int>(); val rs = ArrayList<Int>(); ri.add(cells.size); ri.add(r0.size); for (x in r0.instances) cells.add(x.itemInfo(false)); val repeated_indices = ri; solve_box_layout(BoxLayoutData(alignment = E_LayoutAlignment.Stretch, cells = cells, padding = Padding(begin = 0.0f, end = 0.0f), size = i_flick_7.content_height.value, spacing = 0.0f), repeated_indices) } }
        p_root_1_empty_9_y.bind { (g.g_TrackLayout.cb_top_of.f?.invoke(p_root_1_first_row.value, g.g_TrackLayout.p_generation.value) ?: 0f) }
        p_root_1_first_row.bind { (g.g_TrackLayout.cb_row_at.f?.invoke((-i_flick_7.content_y.value), g.g_TrackLayout.p_generation.value) ?: 0) }
        p_root_1_focus_tick.init(0)
        p_root_1_label_52_implicit_layoutinfo_h.bind { i_label_52.layoutInfo(ctx, true, (-1.0f)) }
        p_root_1_label_52_implicit_layoutinfo_v.bind { i_label_52.layoutInfo(ctx, false, (-1.0f)) }
        p_root_1_label_line.bind { ((g.g_Theme_5.p_label_large.value * 10.0f) / 7.0f) }
        cb_root_1_list_stop_6_accessible_action_default.f = {  run { cb_root_1_list_stop_6_activated.f?.invoke(); Unit }; Unit }
        p_root_1_list_stop_6_asked.bind { g.g_Focus.p_return_tick.value }
        cb_root_1_list_stop_6_gained.f = { a0 -> (if (((!p_root_1_pointer_focus.value) && (a0 != E_FocusReason.WindowActivation))) { run { cb_root_1_focused.f?.invoke(); Unit }; Unit } else { Unit; Unit }); Unit }
        p_root_1_menu_tick.init(0)
        p_root_1_optimized_fade_timer_4_interval.init(800.0f)
        p_root_1_optimized_fade_timer_4_running.init(false)
        cb_root_1_optimized_fade_timer_4_triggered.f = {  run { p_root_1_optimized_fade_timer_4_running.set(false); p_root_1_rectangle_45_recently_moved.set(false) }; Unit }
        p_root_1_optimized_focus_timer_3_interval.init(16.0f)
        p_root_1_optimized_focus_timer_3_running.bind { (p_root_1_wants_focus.value && g.g_Focus.p_player_active.value) }
        cb_root_1_optimized_focus_timer_3_triggered.f = {  run { p_root_1_optimized_focus_timer_3_running.set(false); i_list_stop_6.requestFocus(ctx) }; Unit }
        p_root_1_optimized_restore_timer_2_interval.init(48.0f)
        p_root_1_optimized_restore_timer_2_running.init(false)
        cb_root_1_optimized_restore_timer_2_triggered.f = {  run { p_root_1_optimized_restore_timer_2_running.set(false); f_reveal((-p_root_1_restore_y.value)); p_root_1_restoring.set(false); g.g_TrackLayout.p_scroll_y.set(i_flick_7.content_y.value) }; Unit }
        p_root_1_pointer_focus.init(false)
        p_root_1_rectangle_45_content_y.bind { i_flick_7.content_y.value }
        p_root_1_rectangle_45_drag_thumb_top.init(0.0f)
        p_root_1_rectangle_45_dragging.init(false)
        p_root_1_rectangle_45_range.bind { maxOf(0.0f, (i_flick_7.content_height.value - p_root_1_height.value)) }
        p_root_1_rectangle_45_recently_moved.init(false)
        cb_root_1_rectangle_45_scroll_to.f = { a0 -> i_flick_7.content_y.set(a0); Unit }
        p_root_1_rectangle_45_scrollable.bind { ((p_root_1_rectangle_45_range.value > 0.5f) && (p_root_1_height.value > 0.0f)) }
        p_root_1_rectangle_45_thumb_active.bind { (p_root_1_rectangle_45_dragging.value || ((i_zone_touch_49.has_hover.value && (i_zone_touch_49.mouse_y.value >= p_root_1_rectangle_45_thumb_top.value)) && (i_zone_touch_49.mouse_y.value <= (p_root_1_rectangle_45_thumb_top.value + p_root_1_rectangle_45_thumb_height.value)))) }
        p_root_1_rectangle_45_thumb_height.bind { (if (p_root_1_rectangle_45_scrollable.value) run { val tmp_root_1_rectangle_45_height = p_root_1_height.value; minOf(tmp_root_1_rectangle_45_height, maxOf(48.0f, (bf_Round((((tmp_root_1_rectangle_45_height * tmp_root_1_rectangle_45_height) / i_flick_7.content_height.value) / 1.0f)).toFloat() * 1.0f))) } else 0.0f) }
        p_root_1_rectangle_45_thumb_top.bind { (bf_Round(((p_root_1_rectangle_45_travel.value * run { val tmp_root_1_rectangle_45_range = p_root_1_rectangle_45_range.value; (if ((tmp_root_1_rectangle_45_range > 0.0f)) maxOf(0.0f, minOf(((-i_flick_7.content_y.value) / tmp_root_1_rectangle_45_range), 1.0f)) else 0.0f) }) / 1.0f)).toFloat() * 1.0f) }
        p_root_1_rectangle_45_travel.bind { maxOf(0.0f, (p_root_1_height.value - p_root_1_rectangle_45_thumb_height.value)) }
        p_root_1_restore_y.init(0.0f)
        p_root_1_restoring.init(false)
    }
    private fun init1() {
        p_root_1_ring_height.init(48.0f)
        p_root_1_ring_index.init(-1)
        p_root_1_ring_offset.init(0.0f)
        p_root_1_ring_place.init(-1)
        p_root_1_ring_tick.init(0)
        p_root_1_row_min_height.bind { maxOf(48.0f, (g.g_TextSize_7.f_line_height(p_root_1_title_size.value) + 24.0f)) }
        p_root_1_row_two_line_height.bind { maxOf(72.0f, ((((12.0f + g.g_TextSize_7.f_line_height(p_root_1_title_size.value)) + 2.0f) + ((g.g_Theme_5.p_body_small.value * 4.0f) / 3.0f)) + 12.0f)) }
        p_root_1_rows.bind { listOf<S_TrackListRow>() }
        p_root_1_scroll_tick.init(0)
        p_root_1_small_line.bind { ((g.g_Theme_5.p_body_small.value * 4.0f) / 3.0f) }
        p_root_1_thumb_48_thumb_width.bind { (if (g.g_LastInput_8.p_touch.value) 4.0f else (if (p_root_1_rectangle_45_thumb_active.value) 8.0f else 4.0f)) }
        p_root_1_thumb_48_width.anim = { PropertyAnimation(angle_interpolation = E_AngleInterpolation.Linear, delay = 0.0f.toInt(), direction = E_AnimationDirection.Normal, duration = 100.0f.toInt(), easing = LINEAR, enabled = (true && (!ctx.reducedMotion)), iteration_count = 1.0f) }; p_root_1_thumb_48_width.bind { p_root_1_thumb_48_thumb_width.value }
        p_root_1_thumb_48_x.anim = { PropertyAnimation(angle_interpolation = E_AngleInterpolation.Linear, delay = 0.0f.toInt(), direction = E_AnimationDirection.Normal, duration = 100.0f.toInt(), easing = LINEAR, enabled = (true && (!ctx.reducedMotion)), iteration_count = 1.0f) }; p_root_1_thumb_48_x.bind { (if (g.g_LastInput_8.p_touch.value) 0.0f else ((12.0f - p_root_1_thumb_48_thumb_width.value) / 2.0f)) }
        p_root_1_title_size.bind { g.g_Sp.f_of(14.0f) }
        p_root_1_wants_focus.init(false)
        i_root_clip_5.clip.init(true)
        i_list_stop_6.enabled.bind { g.g_Focus.p_player_active.value }
        i_list_stop_6.focus_gained.f = { a0 -> run { g.g_Focus.p_before_message.set(p_root_1_list_stop_6_number.value); g.g_Focus.p_zone.set(2); g.g_Focus.p_label.set("track-list"); run { cb_root_1_list_stop_6_gained.f?.invoke(a0); Unit } }; Unit }
        i_list_stop_6.focus_lost.f = { a0 -> run { (if ((g.g_Focus.p_zone.value == 2)) { g.g_Focus.p_zone.set(0); Unit } else { Unit; Unit }); (if ((g.g_Focus.p_label.value == "track-list")) { g.g_Focus.p_label.set(""); Unit } else { Unit; Unit }); run { cb_root_1_list_stop_6_lost.f?.invoke(a0); Unit } }; Unit }
        i_list_stop_6.focus_on_click.init(false)
        i_list_stop_6.focus_on_tab_navigation.init(true)
        i_list_stop_6.key_pressed.f = { a0 -> (if ((!(cb_root_1_list_stop_6_extra_key.f?.invoke(a0) ?: false))) E_EventResult.Reject else E_EventResult.Accept) }
        i_flick_7.content_height.bind { g.g_TrackLayout.p_total_height.value }
        i_flick_7.content_width.bind { p_root_1_width.value }
        i_flick_7.interactive.init(true)
        i_flick_7.mouse_drag_pan_enabled.init(true)
        i__Opacity_43.opacity.anim = { PropertyAnimation(angle_interpolation = E_AngleInterpolation.Linear, delay = 0.0f.toInt(), direction = E_AnimationDirection.Normal, duration = 150.0f.toInt(), easing = LINEAR, enabled = (true && (!ctx.reducedMotion)), iteration_count = 1.0f) }; i__Opacity_43.opacity.bind { (if (g.g_LastInput_8.p_touch.value) (if (p_root_1_rectangle_45_recently_moved.value) 1.0f else 0.0f) else 1.0f) }
        i__visibility_44.clip.bind { (!p_root_1_rectangle_45_scrollable.value) }
        i__visibility_44.is_visibility_clip.init(true)
        i__visibility_46.clip.bind { (!(!g.g_LastInput_8.p_touch.value)) }
        i__visibility_46.is_visibility_clip.init(true)
        i_rectangle_47.background.bind { SolidColor((if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFF44464F) else Color(0xFFC5C6D0))) }
        i_rectangle_47.border_radius.init(2.0f)
        i_thumb_48.background.anim = { PropertyAnimation(angle_interpolation = E_AngleInterpolation.Linear, delay = 0.0f.toInt(), direction = E_AnimationDirection.Normal, duration = 100.0f.toInt(), easing = LINEAR, enabled = (true && (!ctx.reducedMotion)), iteration_count = 1.0f) }; i_thumb_48.background.bind { SolidColor((if (p_root_1_rectangle_45_thumb_active.value) (if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFFC5C6D0) else Color(0xFF585A65)) else (if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFF8E9099) else Color(0xFF757780)))) }
        i_thumb_48.border_radius.bind { (p_root_1_thumb_48_thumb_width.value / 2.0f) }
        i_zone_touch_49.enabled.bind { ((!g.g_LastInput_8.p_touch.value) && p_root_1_rectangle_45_scrollable.value) }
        i_zone_touch_49.mouse_cursor.bind { (if (p_root_1_rectangle_45_dragging.value) E_BuiltInMouseCursor.Grabbing else (if (p_root_1_rectangle_45_thumb_active.value) E_BuiltInMouseCursor.Grab else E_BuiltInMouseCursor.Default)) }
        i_zone_touch_49.moved.f = {  (if ((p_root_1_rectangle_45_dragging.value && (p_root_1_rectangle_45_travel.value > 0.0f))) { run { cb_root_1_rectangle_45_scroll_to.f?.invoke(((-p_root_1_rectangle_45_range.value) * maxOf(0.0f, minOf((((p_root_1_rectangle_45_drag_thumb_top.value + i_zone_touch_49.mouse_y.value) - i_zone_touch_49.pressed_y.value) / p_root_1_rectangle_45_travel.value), 1.0f)))); Unit }; Unit } else { Unit; Unit }); Unit }
        i_zone_touch_49.pointer_event.f = { a0 -> run { (if (((a0.button == E_PointerEventButton.Left) && (a0.kind == E_PointerEventKind.Down))) { (if (((i_zone_touch_49.mouse_y.value >= p_root_1_rectangle_45_thumb_top.value) && (i_zone_touch_49.mouse_y.value <= (p_root_1_rectangle_45_thumb_top.value + p_root_1_rectangle_45_thumb_height.value)))) { run { p_root_1_rectangle_45_dragging.set(true); p_root_1_rectangle_45_drag_thumb_top.set(p_root_1_rectangle_45_thumb_top.value) }; Unit } else { run { cb_root_1_rectangle_45_scroll_to.f?.invoke(maxOf((-p_root_1_rectangle_45_range.value), minOf(0.0f, (i_flick_7.content_y.value + (((if ((i_zone_touch_49.mouse_y.value < p_root_1_rectangle_45_thumb_top.value)) 1.0f else (-1.0f)) * p_root_1_height.value) * 0.9f))))); Unit }; Unit }); Unit } else { Unit; Unit }); (if (((a0.kind == E_PointerEventKind.Up) || (a0.kind == E_PointerEventKind.Cancel))) { p_root_1_rectangle_45_dragging.set(false); Unit } else { Unit; Unit }) }; Unit }
        i__visibility_50.clip.init(true)
    }
    private fun init2() {
        i__visibility_50.is_visibility_clip.init(true)
        i_rectangle_51.background.bind { SolidColor((if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFFE4E5F0) else Color(0xFF30323B))) }
        i_rectangle_51.border_radius.init(4.0f)
        i_label_52.color.bind { SolidColor((if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFF000000) else Color(0xFFFFFFFF))) }
        i_label_52.font_size.bind { g.g_Theme_5.p_body_small.value }
        i_label_52.font_weight.init(700)
        i_label_52.height.bind { maxOf(p_root_1_label_52_implicit_layoutinfo_v.value.preferred, p_root_1_label_52_implicit_layoutinfo_v.value.min) }
        i_label_52.horizontal_alignment.init(E_TextHorizontalAlignment.Center)
        i_label_52.text.init("")
        i_label_52.vertical_alignment.init(E_TextVerticalAlignment.Center)
        i_label_52.width.bind { maxOf(p_root_1_label_52_implicit_layoutinfo_h.value.preferred, p_root_1_label_52_implicit_layoutinfo_h.value.min) }
    }
    init { init0(); init1(); init2() }
    override fun w(i: Int): Float = when (i) { 0 -> p_root_1_width.value; 1 -> p_root_1_width.value; 2 -> p_root_1_width.value; 3 -> (if (g.g_LastInput_8.p_touch.value) 4.0f else 12.0f); 5 -> p_root_1_width.value; 6 -> i_flick_7.content_width.value; 7 -> p_root_1_width.value; 10 -> (if (g.g_LastInput_8.p_touch.value) 4.0f else 12.0f); 12 -> p_root_1_thumb_48_width.value; 13 -> (if (g.g_LastInput_8.p_touch.value) 4.0f else 12.0f); 14 -> 4.0f; 15 -> maxOf(18.0f, (p_root_1_label_52_implicit_layoutinfo_h.value.preferred + 10.0f)); 16 -> i_label_52.width.value; else -> 0f }
    override fun h(i: Int): Float = when (i) { 0 -> p_root_1_height.value; 1 -> p_root_1_height.value; 2 -> p_root_1_height.value; 3 -> p_root_1_height.value; 5 -> p_root_1_height.value; 6 -> i_flick_7.content_height.value; 7 -> i_flick_7.content_height.value; 10 -> p_root_1_height.value; 12 -> p_root_1_rectangle_45_thumb_height.value; 13 -> p_root_1_height.value; 14 -> p_root_1_height.value; 15 -> 18.0f; 16 -> i_label_52.height.value; else -> 0f }
    override fun x(i: Int): Float = when (i) { 0 -> p_root_1_x.value; 3 -> (p_root_1_width.value - (if (g.g_LastInput_8.p_touch.value) 4.0f else 12.0f)); 6 -> i_flick_7.content_x.value; 7 -> ((i_flick_7.content_width.value - p_root_1_width.value) / 2.0f); 12 -> p_root_1_thumb_48_x.value; 14 -> 4.0f; 15 -> ((p_root_1_width.value - maxOf(18.0f, (p_root_1_label_52_implicit_layoutinfo_h.value.preferred + 10.0f))) - 4.0f); 16 -> ((maxOf(18.0f, (p_root_1_label_52_implicit_layoutinfo_h.value.preferred + 10.0f)) - i_label_52.width.value) / 2.0f); else -> 0f }
    override fun y(i: Int): Float = when (i) { 0 -> p_root_1_y.value; 6 -> i_flick_7.content_y.value; 7 -> p_root_1_empty_9_y.value; 12 -> p_root_1_rectangle_45_thumb_top.value; 15 -> 4.0f; 16 -> ((18.0f - i_label_52.height.value) / 2.0f); else -> 0f }
    private fun acc2() = Acc(actionDefault = { run { cb_root_1_list_stop_6_accessible_action_default.f?.invoke(); Unit }; Unit }, delegateFocus = { numberText(p_root_1_ring_place.value) }, itemCount = { numberText(p_root_1_rows.value.size) }, label = { "Tracks" }, role = { E_AccessibleRole.List })
    private fun acc10() = Acc(label = { "Scroll position" }, role = { E_AccessibleRole.Slider }, value = { (("" + numberText(bf_Round(((-i_flick_7.content_y.value) / 1.0f)))) + "") }, valueMaximum = { numberText((p_root_1_rectangle_45_range.value / 1.0f)) }, valueMinimum = { numberText(0.0f) })
    private fun acc16() = Acc(label = { "" }, role = { E_AccessibleRole.Text })
    override fun acc(i: Int): Acc? = when (i) { 2 -> acc2(); 10 -> acc10(); 16 -> acc16(); else -> null }
    override fun layoutInfo(horizontal: Boolean): LayoutInfo = if (horizontal) LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f) else LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 1.0f)
    override fun start(r: Running) { 
        run { run { g.g_TrackLayout.p_built_rows.set(p_root_1_built_count.value); (if ((g.g_TrackLayout.p_applied_tick.value != 0)) { run { f_reveal(0.0f); g.g_TrackLayout.p_applied_tick.set(0) }; Unit } else { f_reveal((-g.g_TrackLayout.p_scroll_y.value)); Unit }) } }

        run { run { g.g_Focus.p_stops_made.set((g.g_Focus.p_stops_made.value + 1)); p_root_1_list_stop_6_number.set(g.g_Focus.p_stops_made.value) } }

        r.onChange({ p_root_1_active.value }) { run { run { p_root_1_restore_y.set(g.g_TrackLayout.p_scroll_y.value); p_root_1_restoring.set(true); f_reveal((-p_root_1_restore_y.value)); p_root_1_optimized_restore_timer_2_running.set(true) } } }

        r.onChange({ p_root_1_built_count.value }) { run { run { g.g_TrackLayout.p_built_rows.set(p_root_1_built_count.value); run { g.g_TrackLayout.cb_viewport_changed.f?.invoke(p_root_1_first_row.value, p_root_1_built_count.value); Unit } } } }

        r.onChange({ p_root_1_first_row.value }) { run { run { g.g_TrackLayout.cb_viewport_changed.f?.invoke(p_root_1_first_row.value, p_root_1_built_count.value); Unit } } }

        r.onChange({ p_root_1_focus_tick.value }) { run { (if ((p_root_1_wants_focus.value && g.g_Focus.p_player_active.value)) { i_list_stop_6.requestFocus(ctx); Unit } else { Unit; Unit }) } }

        r.onChange({ p_root_1_height.value }) { run { run { cb_root_1_page_rows.f?.invoke(maxOf(1.0f, bf_Floor((p_root_1_height.value / 48.0f)).toFloat()).toInt()); Unit } } }

        r.onChange({ p_root_1_list_stop_6_asked.value }) { run { (if ((g.g_Focus.p_return_to.value == p_root_1_list_stop_6_number.value)) { i_list_stop_6.requestFocus(ctx); Unit } else { Unit; Unit }) } }

        r.onChange({ p_root_1_menu_tick.value }) { run { run { cb_root_1_open_menu.f?.invoke(-1, (p_root_1_absolute_position.value.x + 32.0f), (p_root_1_absolute_position.value.y + maxOf(8.0f, minOf((p_root_1_height.value - 8.0f), (i_flick_7.content_y.value + 40.0f))))); Unit } } }

        r.onChange({ p_root_1_optimized_fade_timer_4_interval.value }) { run { Unit } }

        r.onChange({ p_root_1_optimized_fade_timer_4_running.value }) { run { Unit } }

        r.onChange({ p_root_1_optimized_focus_timer_3_interval.value }) { run { Unit } }

        r.onChange({ p_root_1_optimized_focus_timer_3_running.value }) { run { Unit } }

        r.onChange({ p_root_1_optimized_restore_timer_2_interval.value }) { run { Unit } }

        r.onChange({ p_root_1_optimized_restore_timer_2_running.value }) { run { Unit } }

        r.onChange({ p_root_1_rectangle_45_content_y.value }) { run { (if (g.g_LastInput_8.p_touch.value) { run { p_root_1_rectangle_45_recently_moved.set(true); p_root_1_optimized_fade_timer_4_running.set(false); p_root_1_optimized_fade_timer_4_running.set(true) }; Unit } else { Unit; Unit }) } }

        r.onChange({ p_root_1_ring_tick.value }) { run { f_keep_row_visible(p_root_1_ring_offset.value, p_root_1_ring_height.value) } }

        r.onChange({ p_root_1_scroll_tick.value }) { run { run { f_reveal(0.0f); g.g_TrackLayout.p_applied_tick.set(0) } } }

        r.onChange({ i_flick_7.content_y.value }) { run { (if ((!p_root_1_restoring.value)) { g.g_TrackLayout.p_scroll_y.set(i_flick_7.content_y.value); Unit } else { Unit; Unit }) } }

        r.timer(t0)
        r.timer(t1)
        r.timer(t2) }
}

class C_SongList(val g: Globals) : Sub() {
    val ctx: SlintContext get() = g.ctx
    val p_root_1_force_dark = Prop<Boolean>(false)
    val p_root_1_ring_height = Prop<Float>(0f)
    val p_root_1_ring_index = Prop<Int>(0)
    val p_root_1_ring_offset = Prop<Float>(0f)
    val p_root_1_ring_place = Prop<Int>(0)
    val p_root_1_ring_tick = Prop<Int>(0)
    val p_root_1_rows = Prop<List<S_TrackListRow>>(emptyList())
    val p_root_1_wants_focus = Prop<Boolean>(false)
    val cb_root_1_focused = Cb<() -> Unit>()
    val cb_root_1_list_key = Cb<(String) -> Boolean>()
    val cb_root_1_open_menu = Cb<(Int, Float, Float) -> Unit>()
    val cb_root_1_play = Cb<(Int) -> Unit>()
    val i_root_1 = WindowItem()
    val i_focusscope_2 = FocusScope()
    val s_tracklistpane_3 = C_TrackListPane_root_1(g)
    private fun init0() {
        i_root_1.background.bind { SolidColor((if (((false || (true && (g.g_Palette_4.p_color_scheme.value == E_ColorScheme.Dark))) != false)) Color(0xFF000000) else Color(0xFFFFFFFF))) }
        i_root_1.default_font_family.init("Inter Variable")
        p_root_1_ring_height.init(48.0f)
        p_root_1_ring_index.init(-1)
        p_root_1_ring_place.init(-1)
        i_root_1.title.bind { "" }
        i_focusscope_2.enabled.init(true)
        i_focusscope_2.focus_on_click.init(true)
        i_focusscope_2.focus_on_tab_navigation.init(true)
        i_focusscope_2.key_pressed.f = { a0 -> (if ((cb_root_1_list_key.f?.invoke(a0.text) ?: false)) E_EventResult.Accept else E_EventResult.Reject) }
        s_tracklistpane_3.cb_root_1_focused.f = {  run { cb_root_1_focused.f?.invoke(); Unit }; Unit }
        s_tracklistpane_3.p_root_1_height.bind { i_root_1.height.value }
        s_tracklistpane_3.cb_root_1_open_menu.f = { a0, a1, a2 -> run { cb_root_1_open_menu.f?.invoke(a0, a1, a2); Unit }; Unit }
        s_tracklistpane_3.cb_root_1_play.f = { a0 -> run { cb_root_1_play.f?.invoke(a0); Unit }; Unit }
        s_tracklistpane_3.p_root_1_ring_height.bind { p_root_1_ring_height.value }
        s_tracklistpane_3.p_root_1_ring_index.bind { p_root_1_ring_index.value }
        s_tracklistpane_3.p_root_1_ring_offset.bind { p_root_1_ring_offset.value }
        s_tracklistpane_3.p_root_1_ring_place.bind { p_root_1_ring_place.value }
        s_tracklistpane_3.p_root_1_ring_tick.bind { p_root_1_ring_tick.value }
        s_tracklistpane_3.p_root_1_rows.bind { p_root_1_rows.value }
        s_tracklistpane_3.p_root_1_wants_focus.bind { p_root_1_wants_focus.value }
        s_tracklistpane_3.p_root_1_width.bind { i_root_1.width.value }
        s_tracklistpane_3.p_root_1_x.bind { ((i_root_1.width.value - i_root_1.width.value) / 2.0f) }
        s_tracklistpane_3.p_root_1_y.bind { ((i_root_1.height.value - i_root_1.height.value) / 2.0f) }
    }
    init { init0() }
    override fun w(i: Int): Float = when (i) { 0 -> i_root_1.width.value; 1 -> i_root_1.width.value; 2 -> i_root_1.width.value; else -> 0f }
    override fun h(i: Int): Float = when (i) { 0 -> i_root_1.height.value; 1 -> i_root_1.height.value; 2 -> i_root_1.height.value; else -> 0f }
    override fun x(i: Int): Float = when (i) { 2 -> s_tracklistpane_3.p_root_1_x.value; else -> 0f }
    override fun y(i: Int): Float = when (i) { 2 -> s_tracklistpane_3.p_root_1_y.value; else -> 0f }
    override fun acc(i: Int): Acc? = when (i) { else -> null }
    override fun layoutInfo(horizontal: Boolean): LayoutInfo = if (horizontal) LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 0.0f) else LayoutInfo(max = 3.4028235E38f, max_percent = 100.0f, min = 0.0f, min_percent = 0.0f, preferred = 0.0f, stretch = 0.0f)
    override fun start(r: Running) { s_tracklistpane_3.start(r); 
        r.onChange({ p_root_1_force_dark.value }) { run { g.g_Palette_4.p_color_scheme.set((if (p_root_1_force_dark.value) E_ColorScheme.Dark else E_ColorScheme.Light)) } }
 }
    override val tree: Node by lazy { Node(i_root_1, At(this, 0))(Node(i_focusscope_2, At(this, 1))(Node(s_tracklistpane_3.i_root_1, At(s_tracklistpane_3, 0), At(this, 2))(Node(s_tracklistpane_3.i_root_clip_5, At(s_tracklistpane_3, 1))(Node(s_tracklistpane_3.i_list_stop_6, At(s_tracklistpane_3, 2))(Node(s_tracklistpane_3.i_flick_7, At(s_tracklistpane_3, 5))(Node(s_tracklistpane_3.i_flick_content_8, At(s_tracklistpane_3, 6))(Node(s_tracklistpane_3.i_empty_9, At(s_tracklistpane_3, 7))(s_tracklistpane_3.r0)))), Node(s_tracklistpane_3.i__Opacity_43, At(s_tracklistpane_3, 3))(Node(s_tracklistpane_3.i__visibility_44, At(s_tracklistpane_3, 9))(Node(s_tracklistpane_3.i_rectangle_45, At(s_tracklistpane_3, 10))(Node(s_tracklistpane_3.i__visibility_46, At(s_tracklistpane_3, 11))(Node(s_tracklistpane_3.i_rectangle_47, At(s_tracklistpane_3, 14))()), Node(s_tracklistpane_3.i_thumb_48, At(s_tracklistpane_3, 12))(), Node(s_tracklistpane_3.i_zone_touch_49, At(s_tracklistpane_3, 13))()))), Node(s_tracklistpane_3.i__visibility_50, At(s_tracklistpane_3, 4))(Node(s_tracklistpane_3.i_rectangle_51, At(s_tracklistpane_3, 15))(Node(s_tracklistpane_3.i_label_52, At(s_tracklistpane_3, 16))())))))) }
}

class SongList(val ctx: SlintContext) {
    val globals = Globals(ctx)
    val view = C_SongList(globals)
    val focused get() = view.cb_root_1_focused
    val force_dark get() = view.p_root_1_force_dark
    val list_key get() = view.cb_root_1_list_key
    val open_menu get() = view.cb_root_1_open_menu
    val play get() = view.cb_root_1_play
    val ring_height get() = view.p_root_1_ring_height
    val ring_index get() = view.p_root_1_ring_index
    val ring_offset get() = view.p_root_1_ring_offset
    val ring_place get() = view.p_root_1_ring_place
    val ring_tick get() = view.p_root_1_ring_tick
    val rows get() = view.p_root_1_rows
    val wants_focus get() = view.p_root_1_wants_focus
    val Focus get() = globals.g_Focus
    val Sp get() = globals.g_Sp
    val TrackLayout get() = globals.g_TrackLayout
}
