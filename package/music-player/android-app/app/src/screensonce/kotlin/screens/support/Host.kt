// slint-compose's generated support code keeps generator names and one-line layout; detekt has no per-file
// config, so this file is suppressed as recorded in doc/troubleshooting/detekt-rejects-slint-compose-generated-kotlin.md.
@file:Suppress("ALL")
package screens.support

import android.content.Context
import android.provider.Settings
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.*
import androidx.compose.ui.input.key.*
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.*
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.*
import kotlinx.coroutines.*

/** What generated code asks its surroundings for: colours of the system, fonts, pictures, the frame clock and open popups. */
class SlintContext(private val app: Context, resolver: FontFamily.Resolver, density: Density, direction: LayoutDirection) {
    var density by mutableStateOf(density)
    val scaleFactor: Float get() = density.density
    var dark by mutableStateOf(false)
    val colorScheme: E_ColorScheme get() = if (dark) E_ColorScheme.Dark else E_ColorScheme.Light
    val accentColor: Color get() = Color.Transparent
    var reducedMotion by mutableStateOf(Settings.Global.getFloat(app.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f)
    internal var window: WindowItem? = null
    val defaultFontSize: Float get() = window?.default_font_size?.value?.takeIf { it > 0f } ?: 12f
    /** The reader's own text size. 1 keeps the desktop's sizes; a screen has to be drawn for it before it can follow the system. */
    var textScale by mutableFloatStateOf(1f)
    val fonts = mutableStateMapOf<String, FontFamily>()
    /** A font named in a .slint file, or the system's own when the host gave none for that name. */
    fun fontFamily(name: String): FontFamily = fonts[name.ifEmpty { window?.default_font_family?.value.orEmpty() }] ?: fonts[""] ?: FontFamily.Default
    val text = TextEngine(this, TextMeasurer(resolver, density, direction, 256))
    val popups = mutableStateListOf<Popup.Shown>()
    internal var reason: E_FocusReason? = null
    internal var lastWasKey = false
    internal var clearFocus: (() -> Unit)? = null
    internal var scope: CoroutineScope? = null
    fun later(ms: Float, f: suspend () -> Unit) { scope?.launch { delay(ms.toLong()); f() } }
    /** The system's own clipboard, as plain text. */
    var clipboard: String?
        get() = (app.getSystemService(Context.CLIPBOARD_SERVICE) as android.content.ClipboardManager).primaryClip?.takeIf { it.itemCount > 0 }?.getItemAt(0)?.coerceToText(app)?.toString()
        set(v) { (app.getSystemService(Context.CLIPBOARD_SERVICE) as android.content.ClipboardManager).setPrimaryClip(android.content.ClipData.newPlainText("", v)) }
    fun openUrl(url: String): Boolean = runCatching { app.startActivity(android.content.Intent(android.content.Intent.ACTION_VIEW, android.net.Uri.parse(url))) }.isSuccess
    private val bitmaps = HashMap<String, ImageBitmap?>()
    fun bitmap(i: Img): ImageBitmap? = i.bitmap ?: i.name?.let { n -> bitmaps.getOrPut(n) { runCatching { app.assets.open(n).use { android.graphics.BitmapFactory.decodeStream(it).asImageBitmap() } }.getOrNull() } }
    fun imageSize(i: Img) = bitmap(i)?.let { Size(it.height.toFloat(), it.width.toFloat()) } ?: Size()
}
internal val LocalQueue = staticCompositionLocalOf<ChangeQueue> { error("not inside SlintView") }

@Composable
fun rememberSlintContext(): SlintContext {
    val c = LocalContext.current; val r = LocalFontFamilyResolver.current; val d = LocalDensity.current; val l = LocalLayoutDirection.current
    val ctx = remember { SlintContext(c, r, d, l) }
    ctx.density = d; ctx.dark = isSystemInDarkTheme()
    return ctx
}

/** Shows a generated component as a piece of Compose UI that fills the room it is given. */
@Composable
fun SlintView(ctx: SlintContext, root: Sub, globals: List<GlobalBase>, modifier: Modifier = Modifier) {
    val scope = rememberCoroutineScope(); val focus = LocalFocusManager.current
    val queue = remember { ChangeQueue(scope) }
    ctx.scope = scope; ctx.clearFocus = { focus.clearFocus(true) }
    LaunchedEffect(Unit) { Clock.run() }
    DisposableEffect(queue) { queue.start(); onDispose { queue.stop() } }
    BoxWithConstraints(modifier.onPreviewKeyEvent { ctx.lastWasKey = true; false }.onKeyEvent { it.key in ARROWS }) {
        (root.tree.item as? WindowItem)?.let { w -> ctx.window = w; w.width.set(maxWidth.value); w.height.set(maxHeight.value) }
        CompositionLocalProvider(LocalQueue provides queue) {
            DisposableEffect(root) { val r = Running(scope, queue); globals.forEach { it.start(r) }; onDispose { r.stop() } }
            // An element starts before the ones a `for` or an `if` makes in it, so the innermost wish for the focus wins, as in Slint.
            Alive(root, ctx)
            Layout({ Element(root.tree, ctx) }) { m, c -> val e = m.map { it.measure(Constraints()) }; layout(c.maxWidth, c.maxHeight) { for (p in e) p.place(0, 0) } }
            for (p in ctx.popups) key(p) { PopupLayer(p, ctx) }
        }
    }
}
private val ARROWS = setOf(Key.DirectionUp, Key.DirectionDown, Key.DirectionLeft, Key.DirectionRight)

@Composable
private fun PopupLayer(p: Popup.Shown, ctx: SlintContext) {
    if (!p.isTooltip) Box(Modifier.fillMaxSize().pointerInput(p) { awaitEachGesture { awaitFirstDown().consume(); if (p.policy != E_PopupClosePolicy.NoAutoClose) p.close() } })
    Alive(p.root, ctx)
    Layout({ Element(p.root.tree, ctx) }) { m, c ->
        val b = m.map { it.measure(Constraints()) }; val a = p.anchor.absolutePosition(ctx); val at = p.position()
        layout(c.maxWidth, c.maxHeight) { for (x in b) x.place(((a.x + at.x) * density).toInt().coerceIn(0, maxOf(0, c.maxWidth - x.width)), ((a.y + at.y) * density).toInt().coerceIn(0, maxOf(0, c.maxHeight - x.height))) }
    }
}
