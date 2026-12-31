// slint-compose's generated support code keeps generator names and one-line layout; detekt has no per-file
// config, so this file is suppressed as recorded in doc/troubleshooting/detekt-rejects-slint-compose-generated-kotlin.md.
@file:Suppress("ALL")
package screens.support

/** A cell of a GridLayout as written: its own row and column, or [AUTO] for the next free place. */
data class GridLayoutInputData(val col: Float = AUTO, val colspan: Float = 1f, val new_row: Boolean = false, val row: Float = AUTO, val rowspan: Float = 1f)
/** What Slint's compiler writes for a row or a column that the .slint file leaves out. */
private const val AUTO = 65536f
/** One cell, once every row and column is known. */
data class GridPlace(val col: Int, val cols: Int, val row: Int, val rows: Int) { fun start(h: Boolean) = if (h) col else row; fun span(h: Boolean) = if (h) cols else rows }
/** All cells of a grid. [flat] is for a cell that asks for its own row or column. */
class GridPlaces(val list: List<GridPlace>, val flat: FloatArray) { companion object { val NONE = GridPlaces(emptyList(), FloatArray(0)) } override fun equals(other: Any?) = other is GridPlaces && other.list == list; override fun hashCode() = list.hashCode() }
data class GridLayoutData(val organized_data: GridPlaces = GridPlaces.NONE, val padding: Padding = Padding(), val size: Float = 0f, val spacing: Float = 0f)

/** Cells follow each other in a row, a new row starts below, and a row or column that is written down moves the place along. */
fun organize_grid_layout(cells: List<GridLayoutInputData>, repeated: List<Int>, steps: List<Int>): GridPlaces {
    var row = 0; var col = 0; var first = true
    val l = cells.map { c ->
        if (c.new_row && !first) { row++; col = 0 }
        first = false
        if (c.row != AUTO) { if (c.row.toInt() != row) col = 0; row = c.row.toInt().coerceAtLeast(0) }
        if (c.col != AUTO) col = c.col.toInt().coerceAtLeast(0)
        GridPlace(col, c.colspan.toInt().coerceAtLeast(0), row, c.rowspan.toInt().coerceAtLeast(0)).also { col += it.cols }
    }
    return GridPlaces(l, laidOut(cells.size, 4, repeated, steps) { i, out, at -> val p = l[i]; out[at] = p.col.toFloat(); out[at + 1] = p.cols.toFloat(); out[at + 2] = p.row.toFloat(); out[at + 3] = p.rows.toFloat() })
}
/** Numbers for each cell, the way the generated code looks them up: cells made by a `for` stand at the end, and the place they would have had says where. */
private fun laidOut(cells: Int, each: Int, repeated: List<Int>, steps: List<Int>, put: (Int, FloatArray, Int) -> Unit): FloatArray {
    val made = steps.indices.sumOf { repeated[it * 2 + 1] * steps[it] }; val fixed = cells - made + steps.size
    val out = FloatArray((fixed + made) * each); var at = 0; var tail = fixed; var i = 0; var r = 0
    while (i < cells || r < steps.size) {
        if (r < steps.size && repeated[r * 2] == i) { val n = repeated[r * 2 + 1] * steps[r]; out[at * each] = (tail * each).toFloat(); out[at * each + 1] = (steps[r] * each).toFloat(); at++; repeat(n) { put(i++, out, tail++ * each) }; r++ } else put(i++, out, at++ * each)
    }
    return out
}

/** The rows or the columns of a grid: each one satisfies every cell in it, and cells over several of them share out what is still missing. */
private fun tracks(places: List<GridPlace>, cells: List<LayoutItemInfo>, h: Boolean, spacing: Float, room: Float): List<Cell> {
    val n = places.maxOfOrNull { it.start(h) + maxOf(1, it.span(h)) } ?: 0
    var info = List(n) { LayoutInfo(stretch = 1f) }; val seen = BooleanArray(n)
    fun of(c: LayoutInfo) = if (room > 0f) c.copy(min = maxOf(c.min, c.min_percent * room / 100f), max = minOf(c.max, c.max_percent * room / 100f)) else c
    info = info.toMutableList().also { t -> places.forEachIndexed { i, p -> if (p.span(h) == 1) { val k = p.start(h); val c = of(cells[i].constraint); t[k] = if (seen[k]) t[k] + c else c; seen[k] = true } } }
    fun List<LayoutInfo>.total(f: (LayoutInfo) -> Float) = minOf(Float.MAX_VALUE.toDouble(), sumOf { f(it).toDouble() }).toFloat()
    places.forEachIndexed { i, p ->
        if (p.span(h) < 2) return@forEachIndexed
        val at = p.start(h) until p.start(h) + p.span(h); val c = of(cells[i].constraint); val gaps = spacing * (p.span(h) - 1)
        fun raise(want: Float, now: (LayoutInfo) -> Float, put: (LayoutInfo, Float) -> LayoutInfo) {
            val t = at.map { info[it] }; if (t.total(now) + gaps >= want) return
            val g = t.map { Cell(now(it), it.max, now(it), it.stretch) }; distribute(g, want - gaps, true)
            val l = info.toMutableList(); at.forEachIndexed { k, x -> l[x] = put(l[x], g[k].size) }; info = l
        }
        raise(c.min, { it.min }) { o, v -> o.copy(min = v) }; raise(c.preferredBounded, { it.preferredBounded }) { o, v -> o.copy(preferred = v) }
    }
    return info.map { Cell(it.min, maxOf(it.min, it.max), maxOf(it.min, minOf(it.preferred, maxOf(it.min, it.max))), it.stretch) }
}

/** Where each cell starts and how long it is. */
fun solve_grid_layout(d: GridLayoutData, cells: List<LayoutItemInfo>, o: E_Orientation, repeated: List<Int>, steps: List<Int>): FloatArray {
    val h = o == E_Orientation.Horizontal; val inner = d.size - d.padding.begin - d.padding.end; val places = d.organized_data.list
    val t = tracks(places, cells, h, d.spacing, inner); val content = inner - d.spacing * (t.size - 1)
    distribute(t, content, content >= t.sumOf { it.size.toDouble() }.toFloat())
    var pos = d.padding.begin; for (c in t) { c.pos = pos; pos += c.size + d.spacing }
    return laidOut(cells.size, 2, repeated, steps) { i, out, at -> val p = places[i]; if (p.span(h) > 0) { val a = t[p.start(h)]; val b = t[p.start(h) + p.span(h) - 1]; out[at] = a.pos; out[at + 1] = b.pos + b.size - a.pos } }
}
fun grid_layout_info(places: GridPlaces, cells: List<LayoutItemInfo>, repeated: List<Int>, steps: List<Int>, spacing: Float, p: Padding, o: E_Orientation): LayoutInfo {
    val t = tracks(places.list, cells, o == E_Orientation.Horizontal, spacing, 0f); val extra = p.begin + p.end + spacing * maxOf(0, t.size - 1)
    if (t.isEmpty()) return LayoutInfo(min = extra, preferred = extra, max = extra)
    return LayoutInfo(min = extra + t.sumOf { it.min.toDouble() }.toFloat(), preferred = extra + t.sumOf { it.pref.toDouble() }.toFloat(), max = minOf(Float.MAX_VALUE.toDouble(), extra + t.sumOf { it.max.toDouble() }).toFloat(), stretch = t.sumOf { it.stretch.toDouble() }.toFloat())
}
/** A solved position or size of a grid cell made by a `for`. */
fun gridCached(cache: FloatArray, index: Int, repeated: Int, stride: Int, child: Int): Float = cache.getOrElse(cache.getOrElse(index) { 0f }.toInt() + repeated * stride + child) { 0f }
