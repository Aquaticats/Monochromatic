// slint-compose's generated support code keeps generator names and one-line layout; detekt has no per-file
// config, so this file is suppressed as recorded in doc/troubleshooting/detekt-rejects-slint-compose-generated-kotlin.md.
@file:Suppress("ALL")
package screens.support

import androidx.compose.foundation.gestures.*
import androidx.compose.foundation.overscroll
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.selection.LocalTextSelectionColors
import androidx.compose.foundation.text.selection.TextSelectionColors
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.*
import androidx.compose.ui.focus.*
import androidx.compose.ui.geometry.*
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.*
import androidx.compose.ui.graphics.drawscope.*
import androidx.compose.ui.input.key.*
import androidx.compose.ui.input.pointer.*
import androidx.compose.ui.input.pointer.PointerEvent as ComposePointerEvent
import androidx.compose.ui.layout.*
import androidx.compose.ui.semantics.*
import androidx.compose.ui.text.*
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.*
import kotlin.math.roundToInt

/** Draws one generated element and everything in it. The element's place comes from its component, never from Compose's own layouts. */
@Composable
internal fun Element(n: Node, ctx: SlintContext) {
    val item = n.item
    val fixed = remember(n) { place(n, ctx).then(look(n, ctx)).then(speak(n)) }
    Layout(content = { Children(n, ctx) }, modifier = fixed.then(behave(item, ctx)), measurePolicy = remember(n) { stack(item) })
}

@Composable
private fun Children(n: Node, ctx: SlintContext) {
    if (n.item is TextInput) TextEditor(n.item, ctx)
    if (n.item is Part) n.item.content()
    for (c in n.children) when (c) {
        is Node -> Element(c, ctx)
        is Rep<*, *> -> Repeated(c, ctx)
    }
}

@Composable
private fun Repeated(r: Rep<*, *>, ctx: SlintContext) {
    for (c in r.instances) key(c) { Alive(c, ctx); Element(c.tree, ctx) }
}

/** Runs a component's change handlers and timers for as long as it is on screen. */
@Composable
internal fun Alive(c: Sub, ctx: SlintContext) {
    val queue = LocalQueue.current; val scope = rememberCoroutineScope()
    DisposableEffect(c) { val r = Running(scope, queue); c.start(r); onDispose { r.stop() } }
}

/** Children all start at the element's corner; each one moves itself. A hidden element leaves its children out, so they are not drawn, hit or read aloud. */
private fun stack(item: Item) = MeasurePolicy { ms, c ->
    if (item is Clip && item.is_visibility_clip.value && item.clip.value) layout(c.minWidth, c.minHeight) {}
    // A part gets exactly the place the .slint file gives its component.
    else { val ps = ms.map { it.measure(if (item is Part) c else Constraints()) }; layout(c.minWidth, c.minHeight) { for (p in ps) p.place(0, 0) } }
}

/** Size is read while measuring and position while placing, so scrolling a list only moves it. */
private fun place(n: Node, ctx: SlintContext): Modifier {
    val o = n.place.owner; val i = n.place.index
    return Modifier.layout { m, c ->
        val px = ctx.scaleFactor
        val p = if (o.w(i).isNaN()) m.measure(c) else m.measure(Constraints.fitPrioritizingWidth(px(o.w(i), px), px(o.w(i), px), px(o.h(i), px), px(o.h(i), px)))
        layout(p.width, p.height) { p.place((o.x(i) * px).roundToInt(), (o.y(i) * px).roundToInt()) }
    }
}
private fun px(dp: Float, px: Float) = (dp * px).roundToInt().coerceIn(0, 200_000)

private fun shape(r: FloatArray, s: Size) = RoundRect(0f, 0f, s.width, s.height, CornerRadius(r[0]), CornerRadius(r[1]), CornerRadius(r[2]), CornerRadius(r[3]))

private fun look(n: Node, ctx: SlintContext): Modifier = when (val it = n.item) {
    is Opacity -> Modifier.graphicsLayer { alpha = it.opacity.value.coerceIn(0f, 1f) }
    is Clip -> Modifier.drawWithContent {
        if (it.is_visibility_clip.value || !it.clip.value) drawContent()
        else { val r = it.radii(ctx.scaleFactor); if (r.all { v -> v == 0f }) clipRect { this@drawWithContent.drawContent() } else clipPath(androidx.compose.ui.graphics.Path().apply { addRoundRect(shape(r, size)) }) { this@drawWithContent.drawContent() } }
    }
    is Flickable -> Modifier.clipToBounds()
    is Bordered -> Modifier.drawBehind {
        val r = it.radii(ctx.scaleFactor); val b = it.border_width.value * ctx.scaleFactor; val fill = it.background.value; val edge = it.border_color.value
        if (b <= 0f || edge.isClear) fillShape(fill, r, 0f)
        else { fillShape(fill, r, b); val p = androidx.compose.ui.graphics.Path().apply { addRoundRect(inset(r, size, b / 2)) }; drawPath(p, edge, style = Stroke(b)) }
    }
    is Rectangle -> Modifier.drawBehind { if (!it.background.value.isClear) drawRect(it.background.value) }
    is WindowItem -> Modifier.drawBehind { if (!it.background.value.isClear) drawRect(it.background.value) }
    is BoxShadow -> Modifier.drawBehind {
        val px = ctx.scaleFactor; val blur = it.blur.value * px
        drawIntoCanvas { c ->
            val p = Paint().apply { color = it.color.value }; if (blur > 0f) p.nativePaint.maskFilter = android.graphics.BlurMaskFilter(blur, android.graphics.BlurMaskFilter.Blur.NORMAL)
            c.save(); c.translate(it.offset_x.value * px, it.offset_y.value * px); c.drawPath(androidx.compose.ui.graphics.Path().apply { addRoundRect(shape(it.radii(px), size)) }, p); c.restore()
        }
    }
    is Path -> Modifier.drawBehind {
        val px = ctx.scaleFactor; val w = it.stroke_width.value * px; val src = it.elements.value.path
        val box = if (it.viewbox_width.value > 0f && it.viewbox_height.value > 0f) Rect(Offset(it.viewbox_x.value, it.viewbox_y.value), Size(it.viewbox_width.value, it.viewbox_height.value)) else src.getBounds()
        if (box.width <= 0f && box.height <= 0f) return@drawBehind
        val iw = (size.width - w).coerceAtLeast(0f); val ih = (size.height - w).coerceAtLeast(0f)
        val fx = iw / box.width; val fy = ih / box.height
        val (sx, sy) = when (it.fit.value) { E_ImageFit.Preserve -> px to px; E_ImageFit.Fill -> fx to fy; E_ImageFit.Cover -> maxOf(fx, fy).let { f -> f to f }; else -> minOf(fx, fy).let { f -> f to f } }
        val m = Matrix().apply { if (it.fit.value != E_ImageFit.Preserve) translate(w / 2 + (iw - box.width * sx) / 2, w / 2 + (ih - box.height * sy) / 2); scale(sx, sy); if (it.fit.value != E_ImageFit.Preserve) translate(-box.left, -box.top) }
        val p = androidx.compose.ui.graphics.Path().apply { addPath(src); transform(m); fillType = if (it.fill_rule.value == E_FillRule.Evenodd) PathFillType.EvenOdd else PathFillType.NonZero }
        if (!it.fill.value.isClear) drawPath(p, it.fill.value)
        if (w > 0f && !it.stroke.value.isClear) drawPath(p, it.stroke.value, style = Stroke(w, miter = it.stroke_miter_limit.value, cap = when (it.stroke_line_cap.value) { E_LineCap.Round -> StrokeCap.Round; E_LineCap.Square -> StrokeCap.Square; else -> StrokeCap.Butt }, join = when (it.stroke_line_join.value) { E_LineJoin.Round -> StrokeJoin.Round; E_LineJoin.Bevel -> StrokeJoin.Bevel; else -> StrokeJoin.Miter }))
    }
    is ImageItem -> Modifier.drawBehind {
        val b = ctx.bitmap(it.source.value) ?: return@drawBehind
        val fx = size.width / b.width; val fy = size.height / b.height
        val (sx, sy) = when (it.image_fit.value) { E_ImageFit.Fill -> fx to fy; E_ImageFit.Cover -> maxOf(fx, fy).let { f -> f to f }; E_ImageFit.Preserve -> ctx.scaleFactor to ctx.scaleFactor; else -> minOf(fx, fy).let { f -> f to f } }
        val w = b.width * sx; val h = b.height * sy; val tint = it.colorize.value
        clipRect { drawImage(b, dstOffset = IntOffset(((size.width - w) / 2).roundToInt(), ((size.height - h) / 2).roundToInt()), dstSize = IntSize(w.roundToInt(), h.roundToInt()), colorFilter = if (tint.isClear) null else ColorFilter.tint(tint.color()), filterQuality = FilterQuality.Medium) }
    }
    is TextInput -> Modifier
    is TextBase -> Modifier.drawWithCache { val (r, at) = ctx.text.lay(it, size.width, size.height); onDrawBehind { drawText(r, it.color.value, at) } }
    is TouchArea, is FocusScope, is TooltipArea, is Empty, is Part, is ContextMenu, is MenuItem -> Modifier
}
private val Brush.isClear get() = this is SolidColor && value.alpha == 0f
private fun inset(r: FloatArray, s: Size, by: Float) = RoundRect(by, by, s.width - by, s.height - by, CornerRadius((r[0] - by).coerceAtLeast(0f)), CornerRadius((r[1] - by).coerceAtLeast(0f)), CornerRadius((r[2] - by).coerceAtLeast(0f)), CornerRadius((r[3] - by).coerceAtLeast(0f)))
private fun DrawScope.fillShape(b: Brush, r: FloatArray, by: Float) {
    if (b.isClear) return
    if (r.all { it == 0f }) drawRect(b, Offset(by, by), Size(size.width - 2 * by, size.height - 2 * by)) else drawPath(androidx.compose.ui.graphics.Path().apply { addRoundRect(inset(r, size, by)) }, b)
}

// ---- touch, keyboard and scrolling ----

@Composable
private fun behave(item: Item, ctx: SlintContext): Modifier = when (item) {
    is TouchArea -> if (item.enabled.value) Modifier.pointerHoverIcon(icon(item.mouse_cursor.value)).pointerInput(item) { touch(item, ctx) } else Modifier
    is TooltipArea -> Modifier.pointerInput(item) { hoverTip(item, ctx) }
    is FocusScope -> remember(item) { keys(item, ctx) }.then(if (item.focus_on_click.value) Modifier.pointerInput(item) { awaitEachGesture { awaitFirstDown(); ctx.reason = E_FocusReason.PointerClick; runCatching { item.focus.requestFocus() }; ctx.reason = null } } else Modifier)
    is Flickable -> scroll(item, ctx)
    is ContextMenu -> if (item.enabled.value && !item.is_menu_bar.value) Modifier.pointerInput(item) { holdOrRightClick(item) } else Modifier
    else -> Modifier
}
private fun icon(c: E_BuiltInMouseCursor): PointerIcon = PointerIcon(when (c) {
    E_BuiltInMouseCursor.None -> android.view.PointerIcon.TYPE_NULL; E_BuiltInMouseCursor.Help -> android.view.PointerIcon.TYPE_HELP; E_BuiltInMouseCursor.Pointer -> android.view.PointerIcon.TYPE_HAND
    E_BuiltInMouseCursor.Progress, E_BuiltInMouseCursor.Wait -> android.view.PointerIcon.TYPE_WAIT; E_BuiltInMouseCursor.Crosshair -> android.view.PointerIcon.TYPE_CROSSHAIR; E_BuiltInMouseCursor.Text -> android.view.PointerIcon.TYPE_TEXT
    E_BuiltInMouseCursor.Alias -> android.view.PointerIcon.TYPE_ALIAS; E_BuiltInMouseCursor.Copy -> android.view.PointerIcon.TYPE_COPY; E_BuiltInMouseCursor.Move -> android.view.PointerIcon.TYPE_ALL_SCROLL; E_BuiltInMouseCursor.NoDrop, E_BuiltInMouseCursor.NotAllowed -> android.view.PointerIcon.TYPE_NO_DROP
    E_BuiltInMouseCursor.Grab -> android.view.PointerIcon.TYPE_GRAB; E_BuiltInMouseCursor.Grabbing -> android.view.PointerIcon.TYPE_GRABBING
    E_BuiltInMouseCursor.ColResize, E_BuiltInMouseCursor.EwResize, E_BuiltInMouseCursor.EResize, E_BuiltInMouseCursor.WResize -> android.view.PointerIcon.TYPE_HORIZONTAL_DOUBLE_ARROW
    E_BuiltInMouseCursor.RowResize, E_BuiltInMouseCursor.NsResize, E_BuiltInMouseCursor.NResize, E_BuiltInMouseCursor.SResize -> android.view.PointerIcon.TYPE_VERTICAL_DOUBLE_ARROW
    E_BuiltInMouseCursor.NeswResize, E_BuiltInMouseCursor.NeResize, E_BuiltInMouseCursor.SwResize -> android.view.PointerIcon.TYPE_TOP_RIGHT_DIAGONAL_DOUBLE_ARROW
    E_BuiltInMouseCursor.NwseResize, E_BuiltInMouseCursor.NwResize, E_BuiltInMouseCursor.SeResize -> android.view.PointerIcon.TYPE_TOP_LEFT_DIAGONAL_DOUBLE_ARROW
    else -> android.view.PointerIcon.TYPE_ARROW
})

// The Final pass lets a scrollable above the row consume a drag before the row sees it, so a drag cancels the press and the list keeps its fling.
private suspend fun PointerInputScope.touch(t: TouchArea, ctx: SlintContext) = awaitPointerEventScope {
    var held: PointerId? = null; var button = E_PointerEventButton.Other; var finger = 0
    fun tell(k: E_PointerEventKind, b: E_PointerEventButton, e: ComposePointerEvent) { t.pointer_event.f?.invoke(PointerEvent(b, k, mods(e.keyboardModifiers), finger)) }
    fun at(p: Offset) { t.mouse_x.set(p.x / density); t.mouse_y.set(p.y / density) }
    fun drop(e: ComposePointerEvent) { if (held != null) { held = null; t.pressed.set(false); if (e.changes.first().type != PointerType.Mouse) t.has_hover.set(false); tell(E_PointerEventKind.Cancel, E_PointerEventButton.Other, e) } }
    try {
        while (true) {
            val e = awaitPointerEvent(PointerEventPass.Final)
            val c = e.changes.firstOrNull { it.id == held } ?: e.changes.first()
            when (e.type) {
                PointerEventType.Enter -> { at(c.position); t.has_hover.set(true) }
                PointerEventType.Exit -> { t.has_hover.set(false) }
                PointerEventType.Scroll -> { val r = t.scroll_event.f?.invoke(PointerScrollEvent(-c.scrollDelta.x * 60, -c.scrollDelta.y * 60, mods(e.keyboardModifiers))); if (r == E_EventResult.Accept) c.consume() }
                else -> if (held == null) {
                    at(c.position)
                    if (c.changedToDown()) {
                        held = c.id; ctx.lastWasKey = false; if (c.type != PointerType.Mouse) t.has_hover.set(true)
                        finger = if (c.type == PointerType.Mouse) 0 else c.id.value.toInt() + 1
                        button = if (e.buttons.isSecondaryPressed) E_PointerEventButton.Right else if (e.buttons.isTertiaryPressed) E_PointerEventButton.Middle else E_PointerEventButton.Left
                        if (button == E_PointerEventButton.Left) { t.pressed_x.set(t.mouse_x.value); t.pressed_y.set(t.mouse_y.value); t.pressed.set(true) }
                        c.consume(); tell(E_PointerEventKind.Down, button, e)
                    } else tell(E_PointerEventKind.Move, E_PointerEventButton.Other, e)
                } else if (c.isConsumed && !c.changedToUpIgnoreConsumed()) drop(e) // a list took the finger to scroll
                else if (c.changedToUpIgnoreConsumed()) {
                    at(c.position); held = null
                    val inside = c.position.x >= 0 && c.position.y >= 0 && c.position.x < size.width && c.position.y < size.height
                    if (button == E_PointerEventButton.Left && inside && t.pressed.value) t.clicked.f?.invoke()
                    if (button == E_PointerEventButton.Left) t.pressed.set(false)
                    tell(E_PointerEventKind.Up, button, e); c.consume(); if (c.type != PointerType.Mouse) t.has_hover.set(false)
                } else { at(c.position); tell(E_PointerEventKind.Move, E_PointerEventButton.Other, e); t.moved.f?.invoke() }
            }
        }
    } finally { if (held != null) { t.pressed.set(false); t.pointer_event.f?.invoke(PointerEvent(kind = E_PointerEventKind.Cancel)) }; t.has_hover.set(false) }
}
/** A right click opens a menu, and so does a long press of a finger. */
private suspend fun PointerInputScope.holdOrRightClick(m: ContextMenu) = awaitEachGesture {
    val d = awaitFirstDown(false, PointerEventPass.Initial)
    val open = if (d.type == PointerType.Mouse) currentEvent.buttons.isSecondaryPressed else awaitLongPressOrCancellation(d.id) != null
    if (open) { d.consume(); m.show.f?.invoke(LogicalPosition(d.position.x / density, d.position.y / density)) }
}
private suspend fun PointerInputScope.hoverTip(t: TooltipArea, ctx: SlintContext) = awaitPointerEventScope {
    while (true) {
        val e = awaitPointerEvent(PointerEventPass.Initial); val c = e.changes.first()
        if (c.type != PointerType.Mouse) continue
        if (e.type == PointerEventType.Enter || e.type == PointerEventType.Move) { t.mouse_x.set(c.position.x / density); t.mouse_y.set(c.position.y / density); if (!t.has_hover.value) { t.has_hover.set(true); ctx.later(t.delay.value) { if (t.has_hover.value) t.show.f?.invoke() } } }
        else if (t.has_hover.value) { t.has_hover.set(false); t.hide.f?.invoke() }
    }
}
private fun mods(m: PointerKeyboardModifiers) = KeyboardModifiers(m.isAltPressed, m.isCtrlPressed, m.isMetaPressed, m.isShiftPressed)

/** Key names as Slint spells them: the character itself, or a private-use character for keys without one (i-slint-common/key_codes.rs). */
internal fun keyText(e: androidx.compose.ui.input.key.KeyEvent): String = when (e.key) {
    Key.DirectionUp -> "\uf700"; Key.DirectionDown -> "\uf701"; Key.DirectionLeft -> "\uf702"; Key.DirectionRight -> "\uf703"
    Key.MoveHome -> "\uf729"; Key.MoveEnd -> "\uf72b"; Key.PageUp -> "\uf72c"; Key.PageDown -> "\uf72d"; Key.Menu -> "\uf735"; Key.Insert -> "\uf727"
    Key.Enter, Key.NumPadEnter -> "\n"; Key.Escape -> "\u001b"; Key.Tab -> if (e.isShiftPressed) "\u0019" else "\t"; Key.Backspace -> "\u0008"; Key.Delete -> "\u007f"
    Key.ShiftLeft -> "\u0010"; Key.CtrlLeft -> "\u0011"; Key.AltLeft -> "\u0012"; Key.MetaLeft -> "\u0017"
    Key.F1, Key.F2, Key.F3, Key.F4, Key.F5, Key.F6, Key.F7, Key.F8, Key.F9, Key.F10, Key.F11, Key.F12 -> (0xf704 + e.nativeKeyEvent.keyCode - android.view.KeyEvent.KEYCODE_F1).toChar().toString()
    else -> e.nativeKeyEvent.getUnicodeChar(e.nativeKeyEvent.metaState and (android.view.KeyEvent.META_CTRL_MASK or android.view.KeyEvent.META_ALT_MASK).inv()).let { if (it == 0) "" else String(Character.toChars(it)) }
}
private fun slintKey(e: androidx.compose.ui.input.key.KeyEvent) = KeyEvent(keyText(e), KeyboardModifiers(e.isAltPressed, e.isCtrlPressed, e.isMetaPressed, e.isShiftPressed), e.nativeKeyEvent.repeatCount > 0)
private fun offer(e: androidx.compose.ui.input.key.KeyEvent, down: Cb<(KeyEvent) -> E_EventResult>, up: Cb<(KeyEvent) -> E_EventResult>): Boolean {
    val f = (if (e.type == KeyEventType.KeyDown) down else up).f ?: return false
    return f(slintKey(e)) == E_EventResult.Accept
}

private fun keys(s: FocusScope, ctx: SlintContext) = Modifier.focusRequester(s.focus)
    .onFocusChanged {
        if (it.isFocused == s.has_focus.value) return@onFocusChanged
        s.has_focus.set(it.isFocused)
        val why = ctx.reason ?: if (ctx.lastWasKey) E_FocusReason.TabNavigation else E_FocusReason.Programmatic
        s.focus_changed_event.f?.invoke(why); (if (it.isFocused) s.focus_gained else s.focus_lost).f?.invoke(why)
    }
    .onPreviewKeyEvent { offer(it, s.capture_key_pressed, s.capture_key_released) }
    .onKeyEvent { offer(it, s.key_pressed, s.key_released) }
    .focusProperties { canFocus = s.enabled.value && (s.focus_on_tab_navigation.value || ctx.reason != null) }
    .focusTarget()

/** A Flickable moves with Android's own scrolling, so it has the platform's fling, wheel and TalkBack scroll actions. */
@Composable
private fun scroll(f: Flickable, ctx: SlintContext): Modifier {
    val o = f.node!!.place
    fun low() = minOf(0f, o.owner.h(o.index) - f.content_height.value)
    fun left() = minOf(0f, o.owner.w(o.index) - f.content_width.value)
    val y = remember(f) { ScrollableState { d -> val px = ctx.scaleFactor; val a = f.content_y.value; val b = (a + d / px).coerceIn(low(), 0f); if (b != a) { f.content_y.set(b); f.flicked.f?.invoke() }; (b - a) * px } }
    val x = remember(f) { ScrollableState { d -> val px = ctx.scaleFactor; val a = f.content_x.value; val b = (a + d / px).coerceIn(left(), 0f); if (b != a) { f.content_x.set(b); f.flicked.f?.invoke() }; (b - a) * px } }
    val wide by remember(f) { derivedStateOf { left() < 0f } }
    val on = f.interactive.value
    val stretch = androidx.compose.foundation.rememberOverscrollEffect()
    return Modifier.overscroll(stretch).scrollable(y, Orientation.Vertical, stretch, on).then(if (wide) Modifier.scrollable(x, Orientation.Horizontal, on) else Modifier).semantics {
        val px = ctx.scaleFactor
        if (low() < 0f) { verticalScrollAxisRange = ScrollAxisRange({ -f.content_y.value * px }, { -low() * px }); scrollBy { _, dy -> y.dispatchRawDelta(-dy); true } }
        isTraversalGroup = true
    }
}

@Composable
private fun TextEditor(t: TextInput, ctx: SlintContext) {
    val s = ctx.text.style(t)
    val shown = if (t.field.text == t.text.value) t.field else TextFieldValue(t.text.value, TextRange(t.text.value.length))
    CompositionLocalProvider(LocalTextSelectionColors provides TextSelectionColors(t.color.value.color(), t.selection_background_color.value)) {
        BasicTextField(shown, { v ->
            val changed = v.text != t.text.value; if (changed) t.note(shown); t.field = v
            t.cursor_position_byte_offset.set(byteOf(v.text, v.selection.end)); t.anchor_position_byte_offset.set(byteOf(v.text, v.selection.start))
            t.preedit_text.set(v.composition?.let { v.text.substring(it.start, it.end) }.orEmpty())
            if (changed) { t.text.set(v.text); t.edited.f?.invoke() }
        }, (t.says?.let { a -> remember(a) { describe(a) } } ?: Modifier).focusRequester(t.focus).onFocusChanged { t.has_focus.set(it.isFocused) }.onPreviewKeyEvent { offer(it, t.key_pressed, t.key_released) }.layout { m, _ -> val w = (t.width.value * density).roundToInt(); val p = m.measure(Constraints.fixedWidth(w)); val h = (t.height.value * density).roundToInt(); val y = when (t.vertical_alignment.value) { E_TextVerticalAlignment.Center -> (h - p.height) / 2; E_TextVerticalAlignment.Bottom -> h - p.height; else -> 0 }; layout(w, p.height) { p.place(0, y) } },
            onTextLayout = { r -> t.cursor_position_changed.f?.let { f -> val c = r.getCursorRect(shown.selection.end.coerceAtMost(r.layoutInput.text.length)); f(LogicalPosition(c.left / ctx.scaleFactor, c.top / ctx.scaleFactor)) } },
            enabled = t.enabled.value, readOnly = t.read_only.value, singleLine = t.single_line.value, textStyle = s.copy(brush = t.color.value), cursorBrush = t.color.value, keyboardOptions = androidx.compose.foundation.text.KeyboardOptions(imeAction = if (t.single_line.value) androidx.compose.ui.text.input.ImeAction.Done else androidx.compose.ui.text.input.ImeAction.Default), keyboardActions = KeyboardActions { t.accepted.f?.invoke() })
    }
}

// ---- accessibility: Slint's accessible-* properties as Compose semantics ----

private fun fieldIn(n: Node): Node? = if (n.item is TextInput) n else n.children.firstNotNullOfOrNull { (it as? Node)?.let(::fieldIn) }
/** A text field is one stop for TalkBack: what a component around it says of itself is said by the field. */
private fun isField(a: Acc?) = runCatching { a?.role?.invoke() }.getOrNull() == E_AccessibleRole.TextInput
private fun speak(n: Node): Modifier {
    val a = n.acc ?: return Modifier
    if (isField(a)) fieldIn(n)?.let { (it.item as TextInput).says = a; return Modifier }
    return describe(a)
}
internal fun describe(a: Acc): Modifier {
    fun on(v: (() -> Any)?) = v?.invoke()?.toString() == "true"
    fun num(v: (() -> Any)?) = v?.invoke()?.toString()?.toFloatOrNull()
    // A thing you press speaks for the texts inside it, so TalkBack makes one stop of it.
    val whole = runCatching { a.role?.invoke() }.getOrNull().let { it == E_AccessibleRole.Button || it == E_AccessibleRole.ListItem || it == E_AccessibleRole.Checkbox || it == E_AccessibleRole.Switch || it == E_AccessibleRole.RadioButton || it == E_AccessibleRole.Tab }
    return Modifier.semantics(mergeDescendants = whole) {
        val role = a.role?.invoke() ?: E_AccessibleRole.None
        if (role == E_AccessibleRole.None) return@semantics
        val label = a.label?.invoke()?.toString().orEmpty()
        when (role) {
            E_AccessibleRole.Text -> { if (label.isEmpty()) return@semantics; text = AnnotatedString(label) }
            E_AccessibleRole.TextInput -> if (label.isNotEmpty()) contentDescription = label
            else -> if (label.isNotEmpty()) contentDescription = label
        }
        when (role) { E_AccessibleRole.Button -> this.role = Role.Button; E_AccessibleRole.Checkbox -> this.role = Role.Checkbox; E_AccessibleRole.Switch -> this.role = Role.Switch; E_AccessibleRole.RadioButton -> this.role = Role.RadioButton; E_AccessibleRole.Tab -> this.role = Role.Tab; E_AccessibleRole.Image -> this.role = Role.Image; E_AccessibleRole.RadioGroup -> selectableGroup(); else -> {} }
        a.description?.invoke()?.toString()?.takeIf { it.isNotEmpty() }?.let { stateDescription = it }
        if (role != E_AccessibleRole.Text && role != E_AccessibleRole.TextInput) a.value?.invoke()?.toString()?.takeIf { it.isNotEmpty() }?.let { stateDescription = it }
        if (on(a.checkable) || a.checked != null) if (role == E_AccessibleRole.RadioButton) selected = on(a.checked) else toggleableState = androidx.compose.ui.state.ToggleableState(on(a.checked))
        if (a.itemSelected != null && on(a.itemSelectable)) selected = on(a.itemSelected)
        if (a.enabled != null && !on(a.enabled)) disabled()
        if (role == E_AccessibleRole.List) num(a.itemCount)?.let { collectionInfo = CollectionInfo(it.toInt(), 1) }
        if (role == E_AccessibleRole.ListItem) num(a.itemIndex)?.let { collectionItemInfo = CollectionItemInfo(it.toInt(), 1, 0, 1) }
        when (a.liveRegion?.invoke()) { E_AccessibleLiveness.Polite -> liveRegion = LiveRegionMode.Polite; E_AccessibleLiveness.Assertive -> liveRegion = LiveRegionMode.Assertive; else -> {} }
        if (role == E_AccessibleRole.Slider || role == E_AccessibleRole.Spinbox) {
            val lo = num(a.valueMinimum) ?: 0f; val hi = num(a.valueMaximum) ?: 1f
            if (hi > lo) progressBarRangeInfo = ProgressBarRangeInfo((num(a.value) ?: lo).coerceIn(lo, hi), lo..hi)
            a.actionSetValue?.let { f -> setProgress { f(numberText(it)); true } }
        }
        a.actionDefault?.let { f -> onClick { f(); true } }
        a.actionExpand?.let { f -> if (on(a.expanded)) collapse { f(); true } else expand { f(); true } }
    }
}
