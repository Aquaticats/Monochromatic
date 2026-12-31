// slint-compose's generated support code keeps generator names and one-line layout; detekt has no per-file
// config, so this file is suppressed as recorded in doc/troubleshooting/detekt-rejects-slint-compose-generated-kotlin.md.
@file:Suppress("ALL")
package screens.support

/** Slint's size request of one element in one direction, and the solver of its row and column layouts (ported from i-slint-core/layout.rs). */
data class LayoutInfo(val max: Float = Float.MAX_VALUE, val max_percent: Float = 100f, val min: Float = 0f, val min_percent: Float = 0f, val preferred: Float = 0f, val stretch: Float = 0f) {
    operator fun plus(o: LayoutInfo) = LayoutInfo(minOf(max, o.max), minOf(max_percent, o.max_percent), maxOf(min, o.min), maxOf(min_percent, o.min_percent), maxOf(preferred, o.preferred), minOf(stretch, o.stretch))
    val preferredBounded get() = maxOf(min, minOf(preferred, max))
}
data class LayoutItemInfo(val constraint: LayoutInfo = LayoutInfo())
data class Padding(val begin: Float = 0f, val end: Float = 0f)
data class BoxLayoutData(val alignment: E_LayoutAlignment = E_LayoutAlignment.Stretch, val cells: List<LayoutItemInfo> = emptyList(), val padding: Padding = Padding(), val size: Float = 0f, val spacing: Float = 0f)

internal class Cell(val min: Float, val max: Float, val pref: Float, val stretch: Float) { var size = pref; var pos = 0f }

internal fun distribute(cells: List<Cell>, room: Float, grow: Boolean) {
    fun can(c: Cell) = if (grow) c.max - c.size else c.size - c.min
    while (true) {
        val open = cells.filter { can(it) > 0f }
        if (open.isEmpty()) return
        val stretch = open.sumOf { it.stretch.toDouble() }.toFloat()
        fun s(c: Cell) = if (stretch <= 0f) 1f else c.stretch
        val most = open.minOf { can(it) / s(it) }
        val now = cells.sumOf { it.size.toDouble() }.toFloat()
        val left = if (grow) room - now else now - room
        if (left <= 0f || most <= 0f) return
        val step = minOf(if (stretch <= 0f) left / open.size else left / stretch, most)
        var given = 0f
        for (c in open) { val v = step * s(c); if (grow) c.size += v else c.size -= v; given += v }
        if (given <= 0f) return
    }
}

fun solve_box_layout(d: BoxLayoutData, repeated: List<Int>): FloatArray {
    val out = FloatArray(d.cells.size * 2 + repeated.size)
    if (d.cells.isEmpty()) return out
    val inner = d.size - d.padding.begin - d.padding.end
    val gaps = d.cells.size - 1
    val content = inner - d.spacing * gaps
    val cells = d.cells.map { val c = it.constraint
        val min = maxOf(c.min, c.min_percent * content / 100f); val max = minOf(c.max, c.max_percent * content / 100f)
        Cell(min, max, maxOf(min, minOf(c.preferred, max)), c.stretch) }
    val pref = cells.sumOf { it.pref.toDouble() }.toFloat()
    var pos = d.padding.begin; var gap = d.spacing
    if (d.alignment == E_LayoutAlignment.Stretch || inner <= pref + d.spacing * gaps) distribute(cells, content, content >= pref)
    else when (d.alignment) {
        E_LayoutAlignment.Center -> pos += (inner - pref - d.spacing * gaps) / 2
        E_LayoutAlignment.End -> pos += inner - pref - d.spacing * gaps
        E_LayoutAlignment.SpaceBetween -> gap = (inner - pref) / gaps
        E_LayoutAlignment.SpaceAround -> { gap = (inner - pref) / (gaps + 1); pos += gap / 2 }
        E_LayoutAlignment.SpaceEvenly -> { gap = (inner - pref) / (gaps + 2); pos += gap }
        else -> {}
    }
    for (c in cells) { c.pos = pos; pos += c.size + gap }
    // Repeated cells sit at the end of the result; their place in the row holds where to look (LayoutCacheGenerator).
    val total = repeated.chunked(2).sumOf { it[1] }
    var tail = out.size / 2 - total; var next = 0; var at = 0
    cells.forEachIndexed { n, c ->
        var o = -1
        while (o < 0) {
            val first = repeated.getOrNull(next * 2)
            if (first != null) {
                if (first == n) { out[at * 2] = (tail * 2).toFloat(); out[at * 2 + 1] = (tail * 2 + 1).toFloat(); at++ }
                if (n >= first) {
                    val count = repeated[next * 2 + 1]
                    if (n - first == count) { tail += count; next++; continue }
                    o = tail + n - first; break
                }
            }
            o = at++
        }
        out[o * 2] = c.pos; out[o * 2 + 1] = c.size
    }
    return out
}

fun box_layout_info(cells: List<LayoutItemInfo>, spacing: Float, p: Padding, alignment: E_LayoutAlignment): LayoutInfo {
    val stretch = alignment == E_LayoutAlignment.Stretch
    if (cells.isEmpty()) { val m = p.begin + p.end; return LayoutInfo(min = m, preferred = m, max = if (stretch) m else Float.MAX_VALUE) }
    val extra = p.begin + p.end + spacing * (cells.size - 1)
    var min = extra; var max = extra; var pref = extra; var s = 0f
    for (c in cells) { min += c.constraint.min; max = minOf(Float.MAX_VALUE, max + c.constraint.max); pref += c.constraint.preferredBounded; s += c.constraint.stretch }
    return LayoutInfo(min = min, max = if (stretch) maxOf(max, min) else Float.MAX_VALUE, preferred = pref, stretch = s)
}

fun box_layout_info_ortho(cells: List<LayoutItemInfo>, p: Padding): LayoutInfo {
    val extra = p.begin + p.end
    val f = cells.fold(LayoutInfo(stretch = Float.MAX_VALUE)) { a, b -> a + b.constraint }
    val max = maxOf(f.max, f.min)
    return LayoutInfo(min = f.min + extra, max = minOf(Float.MAX_VALUE, max + extra), preferred = f.preferred.coerceIn(f.min, max) + extra, stretch = f.stretch)
}

/** A solved position or size of an element made by a `for` or an `if`. */
fun cached(cache: FloatArray, index: Int, repeated: Int, step: Int): Float = cache.getOrElse(cache.getOrElse(index) { 0f }.toInt() + repeated * step) { 0f }
