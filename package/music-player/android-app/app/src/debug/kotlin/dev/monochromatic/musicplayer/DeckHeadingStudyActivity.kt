// Nonfunctional design study. No playback, storage, library access or changes to the shipping deck.
package dev.monochromatic.musicplayer

import android.graphics.Bitmap
import android.os.Bundle
import androidx.compose.ui.graphics.Canvas
import androidx.compose.ui.unit.IntOffset
import android.util.Log
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import dev.monochromatic.musicplayer.core.PlaybackMode
import kotlin.math.abs
import kotlin.math.roundToInt

private const val STUDY_LOG = "HeadingStudy"
private const val PIXEL_DPI = 356f
private const val DENSITY_BASE = 160f
private val touch = 48.dp
private val gap = 8.dp
private val edge = 16.dp

// Each string is invented. The chosen breaks describe a mock, not a general-purpose text layout algorithm.
private data class Sample(val album: String, val song: String, val scale: Float, val albumBreak: String, val songBreak: String)
private val samples = mapOf(
    "camel" to Sample("summerNightRecordings", "09_midnightRadioSignal_liveMix_v3", 1.5f, "summerNight\nRecordings", "09_midnightRadio\nSignal_liveMix_v3"),
    "initials" to Sample("FMRadioAnthology", "11_AutumnNightLiveRemix_HDMix_v2", 1.5f, "FMRadio\nAnthology", "11_AutumnNight\nLiveRemix_HDMix_v2"),
    "hyphens" to Sample("first-light-sessions", "12_after-hours-piano-session_take-02", 1.5f, "first-light-\nsessions", "12_after-hours-\npiano-session_take-02"),
    "pixel" to Sample("超銀河鉄道 (Cosmic Polaris Express)", "Air-Chronicle (Star-Canvas) (月見ユメ (Yume Tsukimi) ver.)", 1.5f,
        "超銀河鉄道 (Cosmic\nPolaris Express)", "Air-Chronicle (Star-Canvas)\n(月見ユメ (Yume Tsukimi) ver.)"),
    "wide" to Sample("灯台劇場 (Lantern Theatre)", "12 月夜の旅人「花見列車と星の街」弦楽四重奏（夜の部・第三楽章）", 1.5f,
        "灯台劇場\n(Lantern Theatre)", "12 月夜の旅人「花見列車と星の街」\n弦楽四重奏（夜の部・第三楽章）"),
    "both" to Sample("Winter Garden Sessions in Osaka vol.4", "06 The Last Tram Home (Acoustic edition)", 1.5f,
        "Winter Garden\nSessions in Osaka vol.4", "06 The Last Tram Home\n(Acoustic edition)"),
    "album" to Sample("夜明けのランタン LANTERN ALBUM vol.3", "05 Tide", 1.5f,
        "夜明けのランタン\nLANTERN ALBUM vol.3", "05 Tide"),
    "track" to Sample("Sun", "08 星の降る街 (Over the Moon) Live at Orion Hall, 2026", 1.5f,
        "Sun", "08 星の降る街 (Over the Moon)\nLive at Orion Hall, 2026"),
    "number" to Sample("Recordings Archive No. 073", "04 Signals from the Edge of Winter, Field Recording 2026", 1.5f,
        "Recordings Archive\nNo. 073", "04 Signals from the Edge of\nWinter, Field Recording 2026"),
    "solid" to Sample("RadioTransmissionArchive", "05_NorthernLightsAfterMidnight_InstrumentalMix_v12", 1.5f,
        "RadioTransmis\nsionArchive", "05_NorthernLightsAfterMid\nnight_InstrumentalMix_v12"),
    "quotes" to Sample("Les échos du printemps", "07 Une nuit à Montréal avec le trio Mirage «Après la pluie»", 1.5f,
        "Les échos\ndu printemps", "07 Une nuit à Montréal avec\nle trio Mirage «Après la pluie»"),
    "min" to Sample("森", "水", 1.5f,
        "森", "水"),
    "short" to Sample("Meadow", "05 Tide", 1.5f,
        "Meadow", "05 Tide"),
)

// Designer-provided word and phrase boundaries for the invented examples, including Japanese.
private val words = mapOf(
    "short" to Pair(emptyList<List<String>>(), emptyList<List<String>>()),
    "min" to Pair(emptyList<List<String>>(), emptyList<List<String>>()),
    "album" to Pair(listOf(listOf("夜明けのランタン", "LANTERN ALBUM vol.3")), emptyList<List<String>>()),
    "camel" to Pair(
        listOf(listOf("summerNight", "Recordings"), listOf("summer…Recordings")),
        listOf(listOf("09_midnightRadio", "Signal_liveMix_v3"),
            listOf("09_midnightRadio…", "liveMix_v3"), listOf("09_midnightRadio…Mix_v3"),
            listOf("09_midnight…Mix_v3"), listOf("09_midnight…v3"), listOf("09…v3")),
    ),
    "initials" to Pair(
        listOf(listOf("FMRadio", "Anthology"), listOf("FM…Anthology")),
        listOf(listOf("11_AutumnNight", "LiveRemix_HDMix_v2"),
            listOf("11_AutumnNightLive", "Remix_HDMix_v2"),
            listOf("11_AutumnNight…", "Remix_HDMix_v2"), listOf("11_Autumn…HDMix_v2"), listOf("11…HDMix_v2")),
    ),
    "hyphens" to Pair(
        listOf(listOf("first-light-", "sessions"), listOf("first-…sessions")),
        listOf(listOf("12_after-hours-", "piano-session_take-02"),
            listOf("12_after-hours-piano-", "session_take-02"),
            listOf("12_after-hours…", "session_take-02"), listOf("12_after-hours…take-02"),
            listOf("12_after…take-02"), listOf("12…take-02")),
    ),
    "solid" to Pair(
        listOf(
            listOf("RadioTransmission", "Archive"),
            listOf("Radio", "TransmissionArchive"),
            listOf("Radio…Archive"),
        ),
        listOf(
            listOf("05_NorthernLightsAfter", "Midnight_InstrumentalMix_v12"),
            listOf("05_NorthernLightsAfter…", "InstrumentalMix_v12"),
            listOf("05_NorthernLights…", "InstrumentalMix_v12"),
            listOf("05_NorthernLights…", "Mix_v12"),
            listOf("05_Northern…", "Mix_v12"),
            listOf("05_NorthernLights…Mix_v12"),
            listOf("05_Northern…Mix_v12"),
            listOf("05_Northern…v12"),
            listOf("05…Mix_v12"),
            listOf("05…v12"),
        ),
    ),
    "pixel" to Pair(
        listOf(
            listOf("超銀河鉄道 (Cosmic", "Polaris Express)"),
            listOf("超銀河鉄道 (…", "Polaris Express)"),
            listOf("超銀河鉄道 (…", "Express)"),
            listOf("超銀河鉄道 (…Express)"),
        ),
        listOf(
            listOf("Air-Chronicle (Star-Canvas)", "(月見ユメ (Yume Tsukimi) ver.)"),
            listOf("Air-Chronicle (Star…", "(Yume Tsukimi) ver.)"),
            listOf("Air-Chronicle (…", "(Yume Tsukimi) ver.)"),
            listOf("Air-Chronicle (Star…", "Tsukimi) ver.)"),
            listOf("Air-Chronicle (…", "Tsukimi) ver.)"),
            listOf("Air-Chronicle…", "ver.)"),
            listOf("Air-Chronicle (…ver.)"),
            listOf("Air…ver.)"),
            listOf("Air…"),
            listOf("Air-Chronicle (…", "ver.)"),
        ),
    ),
    "wide" to Pair(
        listOf(
            listOf("灯台劇場", "(Lantern Theatre)"),
            listOf("灯台劇場 (…Theatre)"),
            listOf("灯台劇場 (…)"),
        ),
        listOf(
            listOf("12 月夜の旅人「花見列車と星の街」", "弦楽四重奏（夜の部・第三楽章）"),
            listOf("12 月夜の旅人「花見列車…", "四重奏（夜の部・第三楽章）"),
            listOf("12 月夜の旅人「…", "夜の部・第三楽章）"),
            listOf("12 月夜の旅人…", "四重奏（夜の部・第三楽章）"),
            listOf("12 月夜の旅人…", "（夜の部・第三楽章）"),
            listOf("12 月夜の旅人…第三楽章）"),
            listOf("12…第三楽章）"),
            listOf("12 月夜の旅人…（夜の部・第三楽章）"),
            listOf("12 月夜の旅人…", "第三楽章）"),
        ),
    ),
    "both" to Pair(
        listOf(
            listOf("Winter Garden", "Sessions in Osaka vol.4"),
            listOf("Winter Garden Sessions", "in Osaka vol.4"),
            listOf("Winter Garden…", "in Osaka vol.4"),
            listOf("Winter Garden…", "Osaka vol.4"),
            listOf("Winter Garden…in Osaka vol.4"),
            listOf("Winter Garden…Osaka vol.4"),
            listOf("Winter…Osaka vol.4"),
            listOf("Winter…vol.4"),
        ),
        listOf(
            listOf("06 The Last Tram Home", "(Acoustic edition)"),
            listOf("06 The Last Tram", "Home (Acoustic edition)"),
            listOf("06 The Last Tram…", "(Acoustic edition)"),
            listOf("06 The Last…", "(Acoustic edition)"),
            listOf("06 The Last…", "edition)"),
            listOf("06 The Last…(Acoustic edition)"),
            listOf("06 The Last Tram…edition)"),
            listOf("06 The Last…edition)"),
            listOf("06 The…edition)"),
            listOf("06…edition)"),
        ),
    ),
    "number" to Pair(
        listOf(
            listOf("Recordings", "Archive No. 073"),
            listOf("Recordings Archive", "No. 073"),
            listOf("Recordings…No. 073"),
            listOf("Recordings…073"),
        ),
        listOf(
            listOf("04 Signals from the Edge of", "Winter, Field Recording 2026"),
            listOf("04 Signals from the Edge…", "Field Recording 2026"),
            listOf("04 Signals from the…", "Field Recording 2026"),
            listOf("04 Signals from…", "Field Recording 2026"),
            listOf("04 Signals from…", "Recording 2026"),
            listOf("04 Signals…", "Recording 2026"),
            listOf("04 Signals from…Recording 2026"),
            listOf("04 Signals…Recording 2026"),
            listOf("04 Signals from…2026"),
            listOf("04 Signals…2026"),
            listOf("04…2026"),
        ),
    ),
    "quotes" to Pair(
        listOf(
            listOf("Les échos", "du printemps"),
            listOf("Les échos…printemps"),
            listOf("Les…printemps"),
        ),
        listOf(
            listOf("07 Une nuit à Montréal avec", "le trio Mirage «Après la pluie»"),
            listOf("07 Une nuit à Montréal…", "Mirage «Après la pluie»"),
            listOf("07 Une nuit à Montréal…", "«Après la pluie»"),
            listOf("07 Une nuit…", "«Après la pluie»"),
            listOf("07 Une nuit à…«Après la pluie»"),
            listOf("07 Une nuit…«Après la pluie»"),
            listOf("07 Une…«Après la pluie»"),
            listOf("07…«Après la pluie»"),
            listOf("07…pluie»"),
        ),
    ),
    "track" to Pair(
        listOf(
            listOf("Sun"),
        ),
        listOf(
            listOf("08 星の降る街 (Over the Moon)", "Live at Orion Hall, 2026"),
            listOf("08 星の降る街 (Over the Moon)…", "at Orion Hall, 2026"),
            listOf("08 星の降る街 (Over…", "Orion Hall, 2026"),
            listOf("08 星の降る街…Orion Hall, 2026"),
            listOf("08 星の降る街…2026"),
        ),
    ),
)

private data class Spelling(val lines: List<String>, val natural: Int, val min: Int, val kept: Int)
private data class WordColumns(val folder: Spelling, val title: Spelling, val albumWidth: Int, val titleWidth: Int, val fill: Boolean, val expanded: Boolean)

class DeckHeadingStudyActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        // The system can restore a task without the sample extras after a debug APK replacement.
        val scene = intent.getStringExtra("scene")
        val treatment = intent.getStringExtra("layout")
        if (scene == null || treatment == null) {
            Log.i(STUDY_LOG, "No preview selected. Closing the unconfigured study.")
            finish()
            return
        }
        val scale = requireNotNull(scene.takeLast(3).toIntOrNull()) / 100f
        val example = samples.getValue(scene.dropLast(3))
        val sample = if (scale < 1.5f) example.copy(scale = scale, albumBreak = example.album, songBreak = example.song)
            else example.copy(scale = scale)
        setContent {
            CompositionLocalProvider(LocalDensity provides Density(PIXEL_DPI / DENSITY_BASE, sample.scale)) {
                playerTheme {
                    Surface(Modifier.fillMaxSize()) {
                        Box(contentAlignment = Alignment.BottomCenter) {
                            studyDeck(sample, treatment, scene)
                        }
                    }
                }
            }
        }
    }
}

// Use restrained type adjustments on full lines only. A word space can absorb more change than a letter pair.
private data class VisibleLine(val text: AnnotatedString, val first: Int, val last: Int, val shift: Int = 0, val baseline: Int = 0, val lineHeight: Int = 0) {
    val span: Int get() = last - first
}

private class StudyType(val measurer: TextMeasurer, val style: TextStyle, val foreground: Color = Color.White, val paper: Color? = null) {
    fun ink(value: String) = probe(AnnotatedString(value))
    // Only the small study text is sampled. Each run is drawn with Compose's own type, weight and spacing.
    // Use actual outline coverage, since the advance includes whitespace after ')' and '…'.
    private fun probe(value: AnnotatedString): VisibleLine {
        val layout = measurer.measure(value, style = style, softWrap = false, maxLines = 1)
        val width = layout.size.width
        val height = layout.size.height
        val guard = height
        val bitmap = Bitmap.createBitmap(width + 2 * guard, height, Bitmap.Config.ARGB_8888)
        paper?.let { bitmap.eraseColor(it.toArgb()) }
        val canvas = android.graphics.Canvas(bitmap)
        canvas.translate(guard.toFloat(), 0f)
        layout.multiParagraph.paint(Canvas(canvas), color = foreground)
        val pixels = IntArray(bitmap.width * bitmap.height)
        bitmap.getPixels(pixels, 0, bitmap.width, 0, 0, bitmap.width, height)
        var left = bitmap.width
        var right = -1
        for (i in pixels.indices) {
            val p = pixels[i]
            val visible = if (paper == null) p ushr 24 >= 128 else
                minOf(p shr 16 and 255, p shr 8 and 255, p and 255) > 129
            if (visible) {
                val x = i % bitmap.width
                left = minOf(x, left)
                right = maxOf(x, right)
            }
        }
        bitmap.recycle()
        check(right >= left)
        return VisibleLine(value, left - guard, right - guard, baseline = layout.firstBaseline.roundToInt(), lineHeight = height)
    }

    // Keep both line starts at the same visible edge. Leave a naturally short line short.
    // Only justify a nearly full line, within the same spacing budget as the selected design.
    fun align(lines: List<AnnotatedString>, whole: String, room: Int, fill: Boolean, folder: Boolean): List<VisibleLine> {
        if (lines.size < 2) {
            val single = lines.single()
            if (!fill) return listOf(VisibleLine(single, 0, 0))
            val old = probe(single)
            val target = room - old.first - 1
            val chosen = if (single.text == whole) old else extendIfPossible(old, whole, target)
            val shift = if (folder) -chosen.first else room - 1 - chosen.last
            Log.i(STUDY_LOG, "outer single=${chosen.text} room=$room range=${chosen.first + shift}..${chosen.last + shift}")
            return listOf(chosen.copy(shift = shift))
        }
        val before = lines.map(::probe)
        val target = before.maxOf { it.span }
        // The control row defines the outer edge. Equalizing the two lines by itself left
        // both ends inset by the unused advance of the wide parenthesis.
        val start = when {
            !fill -> before.minOf { it.first }
            folder -> 0
            else -> room - 1 - target
        }
        return before.map { old ->
            val chosen = when {
                old.span == target -> old
                old == before.last() && before.first().text.text.endsWith("…") ->
                    extendIfPossible(old, whole, target)
                else -> matchWidth(old, target)
            }
            Log.i(STUDY_LOG, "ink=${chosen.text} before=${old.first}..${old.last} after=$start..${start + chosen.span} target=$target")
            chosen.copy(shift = start - chosen.first)
        }
    }

    // Check whether the blank bearing of punctuation can instead show another whole character.
    // This mock handles the BMP letters of the listed examples only.
    private fun extendIfPossible(old: VisibleLine, whole: String, target: Int): VisibleLine {
        val initial = matchWidth(old, target)
        if (initial.span == target) return initial
        val end = old.text.text.substringAfter('…')
        val missing = whole.length - end.length
        if (missing <= 0 || !whole.endsWith(end)) return initial
        val longer = old.text.text.dropLast(end.length) + whole.substring(missing - 1)
        val tight = probe(letters(longer, -0.03f))
        Log.i(STUDY_LOG, "additional glyph for $longer tight=${tight.span} target=$target")
        if (tight.span > target || longer.trim() == old.text.text) return initial
        val fit = matchWidth(tight, target, -0.03f)
        return if (fit.span in initial.span..target) fit else initial
    }

    private fun matchWidth(old: VisibleLine, target: Int, tightest: Float = -0.018f): VisibleLine {
        val raw = old.text.text
        var low = tightest
        var high = 0.022f
        val widest = probe(letters(raw, high))
        if (widest.span < target) return old
        var best = old
        // Stop at a matching raster column or when finer spacing cannot resolve another pixel.
        repeat(10) {
            val middle = (low + high) / 2
            val candidate = probe(letters(raw, middle))
            when {
                candidate.span == target -> return candidate
                candidate.span < target -> {
                    low = middle
                    if (candidate.span > best.span) best = candidate
                }
                else -> high = middle
            }
        }
        return if (widest.span == target) widest else best
    }

    // Keep a cut title on both edges when the range of spacing the two lines allow overlaps.
    // Work within the measured fixed-column comparison; do not stretch genuinely short lines.
    fun alignWords(lines: List<AnnotatedString>, room: Int, fill: Boolean, folder: Boolean): List<VisibleLine> {
        val normal = align(lines, "", room, fill, folder)
        if (!fill || lines.size == 1 || lines.none { '…' in it.text }) return normal
        val close = -0.03f
        val open = 0.088f
        val minimum = lines.maxOf { probe(letters(it.text, close)).span }
        val maximum = minOf(room - 1, lines.minOf { probe(letters(it.text, open)).span })
        if (minimum > maximum) return normal
        val preferred = normal.maxOf { it.span }.coerceIn(minimum, maximum)
        val target = (minimum..maximum).sortedBy { abs(it - preferred) }
        var best = normal
        var error = normal.maxOf { it.span } - normal.minOf { it.span }
        if (error == 0) return normal
        for (size in target) {
            val candidate = lines.map { original ->
                var lo = close
                var hi = open
                var result = probe(original)
                repeat(10) {
                    if (result.span != size) {
                        val trial = (lo + hi) / 2f
                        val line = probe(letters(original.text, trial))
                        if (abs(line.span - size) < abs(result.span - size)) result = line
                        if (line.span > size) hi = trial else lo = trial
                    }
                }
                result
            }
            val delta = candidate.maxOf { it.span } - candidate.minOf { it.span }
            if (delta < error && candidate.maxOf { it.span } < room) {
                error = delta
                val start = if (folder) 0 else room - 1 - candidate.maxOf { it.span }
                best = candidate.map { it.copy(shift = start - it.first) }
            }
            if (error == 0) break
        }
        return best
    }

    fun balancedBreak(whole: String): Int {
        require(whole.all { it in 'A'..'Z' || it in 'a'..'z' })
        return (1 until whole.length).minBy { position ->
            abs(width(whole.take(position)) - width(whole.drop(position)))
        }
    }

    // Two alternatives for the unbroken sample. Keep its outside positions and every glyph.
    // Search widths with this font. No inter-word spacing applies to this ASCII example.
    fun compareTracking(
        lines: List<AnnotatedString>,
        whole: String,
        room: Int,
        fill: Boolean,
        treatment: String,
    ): List<VisibleLine> {
        require(whole.all { it in 'A'..'Z' || it in 'a'..'z' })
        val reference = align(lines, whole, room, fill, true)
        val start = reference.first().let { it.first + it.shift }
        val target = reference.maxOf { it.span }
        // Keep the wider sample measure to isolate the cost of each break.
        val cut = if (treatment == "spread") lines.first().length else balancedBreak(whole)
        val results = listOf(whole.take(cut), whole.drop(cut)).map { raw ->
            val natural = probe(AnnotatedString(raw))
            var best = natural
            var spacing = 0f
            val adjustable = (raw.length - 1).coerceAtLeast(1)
            val em = width("M").coerceAtLeast(1)
            // Derive an initial search interval from the missing pixels, then check the actual raster.
            var low = 0f
            var high = (target - natural.span + 1f) / (adjustable * em)
            if (best.span < target && probe(letters(raw, high)).span < target) high *= 2
            repeat(14) {
                if (best.span != target) {
                    val trial = (low + high) / 2
                    val candidate = probe(letters(raw, trial))
                    if (abs(target - candidate.span) < abs(target - best.span)) {
                        best = candidate
                        spacing = trial
                    }
                    if (candidate.span < target) low = trial else high = trial
                }
            }
            Log.i(STUDY_LOG, "tracking=$treatment text=$raw first=$start end=${start + best.span} needed=$target spacing=$spacing")
            best.copy(shift = start - best.first)
        }
        check(results.joinToString("") { it.text.text } == whole)
        return results
    }

    private fun letters(text: String, step: Float): AnnotatedString = buildAnnotatedString {
        append(text)
        if (step != 0f) {
            addStyle(SpanStyle(letterSpacing = step.em), 0, text.length)
            text.forEachIndexed { index, c ->
                if (c == ' ') addStyle(SpanStyle(letterSpacing = (step * 4f).em), index, index + 1)
            }
        }
    }
    private fun width(value: AnnotatedString): Int =
        measurer.measure(value, style = style, softWrap = false, maxLines = 1).size.width
    fun width(text: String): Int = width(AnnotatedString(text))
    fun needed(text: String): Int = text.lines().maxOf(::width)
    fun spellings(whole: String, forms: List<List<String>>, wrap: Boolean, minimum: Int): List<Spelling> =
        (listOf(listOf(whole)) + forms).filter { wrap || it.size == 1 }.map { lines ->
            Spelling(lines, maxOf(minimum, lines.maxOf(::width)),
                if (paper == null) maxOf(minimum, lines.maxOf(::tight))
                else lines.maxOf { probe(letters(it, -0.018f)).span + 1 },
                lines.sumOf { name -> name.count { it != '…' && it != ' ' } })
        }
    // Width of the visible glyphs at the selected spacing, independent of the advance at either end.
    fun centerInk(symbol: String, space: Int): Int {
        val ink = probe(AnnotatedString(symbol))
        val offset = (space - ink.span - 1) / 2 - ink.first
        Log.i(STUDY_LOG, "separator room=$space extent=${ink.first+offset}..${ink.last+offset}")
        return offset
    }

    fun sharedRange(form: Spelling): IntRange {
        val smallest = form.lines.maxOf { probe(letters(it,-0.03f)).span + 1 }
        val largest = form.lines.minOf { probe(letters(it,0.088f)).span + 1 }
        return smallest..largest
    }

    fun occupy(form: Spelling, room: Int, folder: Boolean, close: Float = -0.018f): List<VisibleLine> = form.lines.map { raw ->
        val goal = room - 1
        var lo = close
        // Borrow the word-fit range for a shorter line after the longer line reaches its guide.
        var hi = if (probe(letters(raw, 0.022f)).span < goal) 0.088f else 0.022f
        var best = probe(AnnotatedString(raw))
        repeat(12) {
            if (best.span != goal) {
                val step = (lo + hi) / 2f
                val candidate = probe(letters(raw, step))
                if (abs(candidate.span - goal) < abs(best.span - goal)) best = candidate
                if (candidate.span < goal) lo = step else hi = step
            }
        }
        val shift = if (folder) -best.first else goal - best.last
        Log.i(STUDY_LOG, "occupy $raw room=$room extent=${best.first+shift}..${best.last+shift}")
        best.copy(shift = shift)
    }
    fun visibleWidth(form: Spelling, step: Float) = form.lines.maxOf { probe(letters(it, step)).span + 1 }
    fun tightPair(first: String, second: String) = maxOf(tight(first), tight(second))
    private fun tight(text: String) = width(letters(text, -0.018f))

    // Preview strings are BMP letters. Authored soft breaks in the sample data separate whole words.
    fun line(text: String, room: Int, fill: Boolean): AnnotatedString {
        if (width(text) <= room && !fill) return AnnotatedString(text)
        val closing = width(text) > room
        val bound = if (closing) -0.018f else 0.022f
        val limit = width(letters(text, bound))
        if (closing && limit > room) return AnnotatedString(text)
        if (abs(limit - width(text)) == 0) return AnnotatedString(text)
        val delta = (room - width(text)).toFloat() / (limit - width(text))
        val step = bound * delta.coerceIn(0f, 1f)
        val adjusted = letters(text, step)
        return if (width(adjusted) <= room) adjusted else letters(text, if (closing) bound else 0f)
    }

    private fun middle(text: String, room: Int): String {
        if (tight(text) <= room) return text
        var front = ""
        var end = ""
        var a = 0
        var b = text.length
        while (a < b) {
            val growHead = width(front) <= width(end)
            val addHead = text.substring(0, a + 1)
            val addEnd = text.substring(b - 1)
            if (growHead && tight(addHead + "…" + end) <= room) {
                front = addHead
                a++
            } else if (tight(front + "…" + addEnd) <= room) {
                end = addEnd
                b--
            } else if (tight(addHead + "…" + end) <= room) {
                front = addHead
                a++
            } else break
        }
        return front.trimEnd() + "…" + end.trimStart()
    }

    fun fit(whole: String, wrapped: String, room: Int, fill: Boolean): List<AnnotatedString> {
        if (tight(whole) <= room || !wrapped.contains('\n')) {
            return listOf(line(middle(whole, room), room, fill && width(whole) > room))
        }
        if (wrapped.lines().all { tight(it) <= room }) {
            return wrapped.lines().map { line(it, room, fill) }
        }
        val head = whole.indices.lastOrNull { tight(whole.take(it).trimEnd() + "…") <= room } ?: 0
        val tail = whole.indices.firstOrNull { tight(whole.drop(it).trimStart()) <= room } ?: whole.length
        if (head >= tail) {
            val center = (head + tail) / 2
            val cut = (1 until whole.length)
                .filter { whole[it] == ' ' && tight(whole.take(it)) <= room && tight(whole.drop(it + 1)) <= room }
                .minByOrNull { abs(it - center) } ?: center
            return listOf(line(whole.take(cut).trimEnd(), room, fill), line(whole.drop(cut).trimStart(), room, fill))
        }
        return listOf(line(whole.take(head).trimEnd() + "…", room, fill), line(whole.drop(tail).trimStart(), room, fill))
    }
}

// Measure each authored break, reserve complete names when possible and distribute the rest to their peers.
private fun wordColumns(sample: Sample, scene: String, folder: StudyType, song: StudyType, room: Int, minimum: Int,
    outerPadding: Int, slashPadding: Int, wrap: Boolean): WordColumns {
    val (albumForms, titleForms) = words.getValue(scene.dropLast(3))
    val albums = folder.spellings(sample.album, albumForms, wrap, minimum)
    val titles = song.spellings(sample.song, titleForms, wrap, minimum)
    val candidates = albums.flatMap { a -> titles.filter { t ->
        a.min + t.min <= room && (scene != "wide100" || t.lines.all { line -> '（' in line || '）' !in line })
    }.map { t -> a to t } }
    val (a,t) = candidates.maxWith(
        compareBy<Pair<Spelling,Spelling>> { it.first.kept + it.second.kept }
            .thenBy { minOf(it.first.kept.toFloat()/albums.first().kept, it.second.kept.toFloat()/titles.first().kept) }
            .thenBy { -it.first.lines.size - it.second.lines.size }
            .thenBy { -maxOf(it.first.natural, it.second.natural) }
    )
    val natural = a.natural + t.natural
    val cut = a.kept + t.kept < albums.first().kept + titles.first().kept
    // A near fit can reach both edges within the usual spacing range, even if no word was cut.
    // Count the outside inset and the gap before the slash toward each side's target area.
    // This leaves a short word at its own width without sacrificing the 48 dp touch target.
    val bodyMinimum = (minimum - outerPadding - slashPadding).coerceAtLeast(0)
    val left = folder.visibleWidth(a, 0f)
    val right = song.visibleWidth(t, 0f)
    val open = 0.022f
    val leftLimit = folder.visibleWidth(a, open)
    val rightLimit = song.visibleWidth(t, open)
    val nearFit = !cut && natural < room && leftLimit + rightLimit >= room
    val fill = cut || natural >= room || nearFit
    val spare = room - natural
    val portion = when {
        fill && left < minimum -> maxOf(bodyMinimum, left, room - rightLimit)
        fill && right < minimum -> room - maxOf(bodyMinimum, right, room - leftLimit)
        nearFit -> (left + (room - left - right) / 2).coerceIn(room - rightLimit, leftLimit)
        else -> (a.natural + spare/2).coerceIn(a.min, room - t.min)
    }
    Log.i(STUDY_LOG, "spacing $scene widths=$left/$right expanded=$leftLimit/$rightLimit space=$room near=$nearFit")
    if (fill) check(portion >= bodyMinimum && room - portion >= bodyMinimum)
    val albumWidth = if (fill) portion else a.natural
    val titleWidth = if (fill) room - portion else t.natural
    Log.i(STUDY_LOG,"words $scene album=${a.lines} title=${t.lines} widths=$albumWidth/$titleWidth fill=$fill")
    return WordColumns(a,t,albumWidth,titleWidth,fill, nearFit || (fill && (left < minimum || right < minimum)))
}

@Composable
private fun wordsPart(type: StudyType, spelling: Spelling, room: Int, isFolder: Boolean, fill: Boolean,
    expanded: Boolean, h: androidx.compose.ui.unit.Dp) {
    val drawn = remember(type, spelling, room, fill, isFolder, expanded) {
        if (expanded) return@remember type.occupy(spelling, room, isFolder)
        val lines = spelling.lines.map { type.line(it, room, fill) }
        // The candidates were cut only at word boundaries. Do not reinsert part of an omitted word.
        type.alignWords(lines, room, fill, isFolder)
    }
    val tint = if (isFolder) MaterialTheme.colorScheme.onSurfaceVariant else MaterialTheme.colorScheme.onSurface
    val width = with(LocalDensity.current) { room.toDp() }
    Column(Modifier.width(width).height(h), verticalArrangement = Arrangement.Center,
        horizontalAlignment = if (!fill && isFolder && drawn.size == 1) Alignment.End else Alignment.Start) {
        for (part in drawn) Text(part.text,
            modifier = Modifier.offset { IntOffset(part.shift, 0) }.wrapContentWidth(Alignment.Start, unbounded = true),
            style = type.style, color = tint, softWrap = false, maxLines = 1)
    }
}

@Composable
private fun studyDeck(sample: Sample, treatment: String, scene: String) {
    val density = LocalDensity.current
    val wrap = sample.scale >= 1.5f
    val style = if (wrap) MaterialTheme.typography.titleSmall else MaterialTheme.typography.titleMedium
    val measurer = rememberTextMeasurer(cacheSize = 512)
    val normal = with(density) { maxOf(touch, measurer.measure(if (wrap || treatment == "paired") "\n" else "", style = style).size.height.toDp()) }
    val stacked = treatment == "stack" && wrap
    val height = if (stacked) touch * 2 else normal
    val model = TransportDeckModel(
        title = sample.song, folderLabel = sample.album, subtitle = "11 of 11  +2.3 dBTP",
        positionSec = 1.0, durationSec = 217.0, playing = false, mode = PlaybackMode.REPEAT,
        shuffleFolderLabel = if (wrap) "超銀河鉄道 (Cosmic Polaris Express)" else "Blue Hour",
    )
    val actions = TransportDeckActions({}, {}, {}, {}, {}, {}, {})
    val ground = deckContainerColorOf(LocalThemeRoles.current)
    Box(Modifier.fillMaxWidth().background(ground).onGloballyPositioned {
        Log.i(STUDY_LOG, "scene=$scene mode=$treatment top=${it.positionInWindow().y} height=${it.size.height} width=${it.size.width}")
    }) {
        transportDeck(model, actions, Modifier.fillMaxWidth().padding(top = height - normal))
        if (treatment != "now") {
            BoxWithConstraints(Modifier.fillMaxWidth().padding(top = edge).height(height)
                .background(ground).padding(horizontal = edge)) {
                val folderType = remember(style, measurer) { StudyType(measurer, style.copy(fontWeight = FontWeight.Medium)) }
                val songType = remember(style, measurer) { StudyType(measurer, style) }
                val available = constraints.maxWidth
                val minimum = with(density) { touch.roundToPx() }
                val separator = songType.width("/") + with(density) { gap.roundToPx() * 2 }
                val room = available - separator
                if (treatment == "paired") {
                    val colors = MaterialTheme.colorScheme
                    val f = remember(style) { StudyType(measurer, folderType.style, colors.onSurfaceVariant, ground) }
                    val t = remember(style) { StudyType(measurer, songType.style, colors.onSurface, ground) }
                    val divider = remember(style) { StudyType(measurer, songType.style, colors.onSurfaceVariant, ground) }
                    val row = remember(scene,available) {
                        fitPair(sample,scene,f,t,divider,available,with(density){edge.roundToPx()},
                            minimum,with(density){gap.roundToPx()})
                    }
                    val h = constraints.maxHeight
                    drawInk(row.folder,row.start,f,row.slash,h)
                    drawInk(listOf(row.slash),row.slashX,divider,row.slash,h)
                    drawInk(row.song,row.songX,t,row.slash,h)
                    return@BoxWithConstraints
                }
                if (treatment == "words") {
                    val columns = remember(folderType, songType, scene, room) {
                        wordColumns(sample, scene, folderType, songType, room, minimum,
                            with(density) { edge.roundToPx() }, with(density) { gap.roundToPx() }, wrap)
                    }
                    Row(Modifier.fillMaxSize(), Arrangement.Center, Alignment.CenterVertically) {
                        wordsPart(folderType, columns.folder, columns.albumWidth, true, columns.fill, columns.expanded, height)
                        val position = remember(songType, separator, columns.expanded) {
                            if (columns.expanded) songType.centerInk("/", separator) else 0
                        }
                        Text("/", style = style, color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.width(with(density) { separator.toDp() }).offset { IntOffset(position, 0) },
                            textAlign = if (columns.expanded) androidx.compose.ui.text.style.TextAlign.Start
                                else androidx.compose.ui.text.style.TextAlign.Center)
                        wordsPart(songType, columns.title, columns.titleWidth, false, columns.fill, columns.expanded, height)
                    }
                    return@BoxWithConstraints
                }
                val naturalAlbum = folderType.width(sample.album)
                val naturalSong = songType.width(sample.song)
                val fitsOne = maxOf(minimum, naturalAlbum) + maxOf(minimum, naturalSong) <= room
                val albumBreak = if (treatment == "natural") {
                    val cut = folderType.balancedBreak(sample.album)
                    sample.album.take(cut) + "\n" + sample.album.drop(cut)
                } else sample.albumBreak
                val albumWant = maxOf(minimum, if (fitsOne) naturalAlbum else folderType.needed(albumBreak))
                val songWant = maxOf(minimum, if (fitsOne) naturalSong else songType.needed(sample.songBreak))
                // Try a word break before "Home" in this sample, if the full album still fits.
                val balanced = minOf(albumWant, maxOf(room - songWant, room / 2))
                val even = if (scene == "wide150") {
                    // The visible width of the next Japanese glyph was just beyond the original budget.
                    // Try the tightest uncut folder before leaving that character out.
                    val pair = sample.albumBreak.lines()
                    folderType.tightPair(pair.first(), pair.last())
                } else if (scene == "both150") {
                    val album = folderType.tightPair("Winter Garden Ses", "sions in Osaka vol.4")
                    val song = songType.tightPair("06 The Last Tram", "Home (Acoustic edition)")
                    Log.i(STUDY_LOG, "word break needs album=$album song=$song room=$room")
                    if (album + song <= room) room - song else balanced
                } else balanced
                val focus = minOf(albumWant, maxOf(folderType.width(sample.album.take(2) + "…" + sample.album.takeLast(3)),
                    minimum, room - songWant))
                val albumWidth = if (treatment == "song") minOf(focus, room - minimum) else even
                val songWidth = minOf(room - albumWidth, songWant)
                val full = albumWant + songWant >= room
                if (stacked) {
                    Column {
                        studyName(folderType, sample.album, sample.album, available, true, false, touch)
                        studyName(songType, sample.song, sample.song, available, false, false, touch)
                    }
                } else {
                    Row(Modifier.fillMaxSize(), Arrangement.Center, Alignment.CenterVertically) {
                        studyName(folderType, sample.album, albumBreak, albumWidth, true, full, height, treatment in listOf("ink", "spread", "flow", "natural"), treatment)
                        Text("/", style = style, color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.width(with(density) { separator.toDp() }), textAlign = androidx.compose.ui.text.style.TextAlign.Center)
                        studyName(songType, sample.song, sample.songBreak, songWidth, false, full, height, treatment in listOf("ink", "spread", "flow", "natural"))
                    }
                }
            }
        }
    }
}

@Composable
private fun studyName(type: StudyType, text: String, split: String, room: Int, folder: Boolean, fill: Boolean,
    height: androidx.compose.ui.unit.Dp, alignInk: Boolean = false, spacingStudy: String = "ink") {
    val lines = remember(type, text, room, fill, split) { type.fit(text, split, room, fill) }
    val parts = remember(type, lines, alignInk, text, room, fill, spacingStudy) {
        when {
            !alignInk -> lines.map { VisibleLine(it, 0, 0) }
            spacingStudy == "spread" || spacingStudy == "flow" -> type.compareTracking(lines, text, room, fill, spacingStudy)
            else -> type.align(lines, text, room, fill, folder)
        }
    }
    val ink = if (folder) MaterialTheme.colorScheme.onSurfaceVariant else MaterialTheme.colorScheme.onSurface
    val width = with(LocalDensity.current) { room.toDp() }
    // Blank width for a short tappable name belongs outside the visible pair.
    val align = if (!fill && folder && parts.size == 1 && room <= with(LocalDensity.current) { touch.roundToPx() }) Alignment.End else Alignment.Start
    Column(Modifier.width(width).height(height), verticalArrangement = Arrangement.Center, horizontalAlignment = align) {
        parts.forEach { measured ->
            val part = measured.text
            val move = if (alignInk) Modifier.offset { IntOffset(measured.shift, 0) }
                .wrapContentWidth(Alignment.Start, unbounded = true) else Modifier
            Text(part, modifier = move, style = type.style, color = ink, softWrap = false, maxLines = 1,
                onTextLayout = { result ->
                    Log.i(STUDY_LOG, "line=$part room=$room draw=${result.size.width} overflow=${result.didOverflowWidth}")
                })
        }
    }
}

// All comparisons use the actual two type weights and the same fixed color cutoff as the screenshot audit.
private data class PairInk(val folder: List<VisibleLine>, val song: List<VisibleLine>, val slash: VisibleLine,
    val start: Int, val slashX: Int, val songX: Int)

private fun fitPair(sample: Sample, scene: String, album: StudyType, title: StudyType, separator: StudyType,
    available: Int, margin: Int, touchWidth: Int, padding: Int): PairInk {
    val slash = separator.ink("/")
    val space = (separator.width("/") + 2 * padding - slash.span - 1) / 2
    val room = available - 2 * space - slash.span - 1
    val columns = wordColumns(sample,scene,album,title,room,touchWidth,margin,space,true)
    fun width(lines: List<VisibleLine>) = lines.maxOf { it.span } + 1
    fun column(type: StudyType, spelling: Spelling, target: Int, isFolder: Boolean): List<VisibleLine> {
        val natural = spelling.lines.map { type.ink(it) }
        if (!columns.fill) return natural
        val fitted = type.occupy(spelling,target,isFolder)
        return fitted.mapIndexed { i, trial ->
            // A genuinely shorter line gets its natural spacing.
            if (trial.span < target - 2) natural[i] else trial
        }
    }
    var a = column(album,columns.folder,columns.albumWidth,true)
    var t = column(title,columns.title,columns.titleWidth,false)
    if (columns.fill && width(a) + width(t) != room) {
        val alt = column(title,columns.title,room-width(a),false)
        if (abs(width(a) + width(alt) - room) < abs(width(a) + width(t) - room)) t = alt
        val other = column(album,columns.folder,room-width(t),true)
        if (abs(width(other) + width(t) - room) < abs(width(a) + width(t) - room)) a = other
    }
    // A whole word can make the second title line just too short. Change the column split
    // only if both title lines can then use the same width, within the accepted tracking range.
    if (columns.fill && t.size == 2 && t.first().span != t.last().span) {
        val overlap = title.sharedRange(columns.title)
        for (goal in overlap.sortedBy { abs(it - width(t)) }) {
            val alternateTitle = title.occupy(columns.title,goal,false,-0.03f)
            if (alternateTitle.any { it.span + 1 != goal }) continue
            val otherWidth = room - goal
            val alternateFolder = album.occupy(columns.folder,otherWidth,true,-0.03f).mapIndexed { i,line ->
                if (line.span < otherWidth - 2) album.ink(columns.folder.lines[i]) else line
            }
            if (width(alternateFolder) != otherWidth) continue
            a = alternateFolder
            t = alternateTitle
            break
        }
    }
    val start = (room - width(a) - width(t)) / 2
    val slashX = start + width(a) + space
    val titleX = slashX + slash.span + 1 + space
    Log.i(STUDY_LOG,"pair $scene at=$start/$slashX/$titleX space=$space sizes=${width(a)}/${width(t)} room=$room " +
        "folder=${a.map{it.text.text}} song=${t.map{it.text.text}}")
    return PairInk(a,t,slash,start,slashX,titleX)
}

// Each column shares the slash baseline, or straddles that baseline by half a line.
// A CJK fallback run can move the baseline in its own line box, even when the box is centered.
@Composable
private fun BoxScope.drawInk(lines: List<VisibleLine>, x: Int, type: StudyType, reference: VisibleLine, height: Int) {
    val pitch = reference.lineHeight
    lines.forEachIndexed { i, line ->
        val delta = if (lines.size == 1) 0 else i * pitch - pitch / 2
        val dy = reference.baseline - line.baseline + delta
        Text(line.text, style = type.style, color = type.foreground, softWrap = false, maxLines = 1,
            modifier = Modifier.offset { IntOffset(x - line.first, (height - pitch) / 2 + dy) }
                .wrapContentSize(Alignment.TopStart, unbounded = true))
    }
}
