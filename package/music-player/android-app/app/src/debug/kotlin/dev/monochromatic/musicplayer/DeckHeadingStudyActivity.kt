// Nonfunctional design study. No playback, storage, library access or changes to the shipping deck.
package dev.monochromatic.musicplayer

import android.os.Bundle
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
    "pixel" to Sample("超銀河鉄道 (Cosmic Polaris Express)", "Air-Chronicle (Star-Canvas) (月見ユメ (Yume Tsukimi) ver.)", 1.5f,
        "超銀河鉄道 (Cosmic\nPolaris Express)", "Air-Chronicle (Star-Canvas)\n(月見ユメ (Yume Tsukimi) ver.)"),
    "album" to Sample("夜明けのランタン LANTERN ALBUM vol.3", "05 Tide", 1f,
        "夜明けのランタン LANTERN ALBUM vol.3", "05 Tide"),
    "short" to Sample("Meadow", "05 Tide", 1.5f, "Meadow", "05 Tide"),
    "both" to Sample("Winter Garden Sessions in Osaka vol.4", "06 The Last Tram Home (Acoustic edition)", 1f,
        "Winter Garden Sessions in Osaka vol.4", "06 The Last Tram Home (Acoustic edition)"),
    "large" to Sample("超銀河鉄道 (Cosmic Polaris Express)", "Air-Chronicle (Star-Canvas) (月見ユメ (Yume Tsukimi) ver.)", 2f,
        "超銀河鉄道 (Cosmic\nPolaris Express)", "Air-Chronicle (Star-Canvas)\n(月見ユメ (Yume Tsukimi) ver.)"),
    "track" to Sample("Sun", "08 星の降る街 (Over the Moon) Live at Orion Hall, 2026", 1.5f,
        "Sun", "08 星の降る街 (Over the Moon)\nLive at Orion Hall, 2026"),
)

class DeckHeadingStudyActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val scene = requireNotNull(intent.getStringExtra("scene"))
        val treatment = requireNotNull(intent.getStringExtra("layout"))
        val sample = samples.getValue(scene)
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
private class StudyType(val measurer: TextMeasurer, val style: TextStyle) {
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
            val cut = (head + tail) / 2
            return listOf(line(whole.take(cut).trimEnd(), room, fill), line(whole.drop(cut).trimStart(), room, fill))
        }
        return listOf(line(whole.take(head).trimEnd() + "…", room, fill), line(whole.drop(tail).trimStart(), room, fill))
    }
}

@Composable
private fun studyDeck(sample: Sample, treatment: String, scene: String) {
    val density = LocalDensity.current
    val wrap = sample.scale >= 1.5f
    val style = if (wrap) MaterialTheme.typography.titleSmall else MaterialTheme.typography.titleMedium
    val measurer = rememberTextMeasurer(cacheSize = 512)
    val normal = with(density) { maxOf(touch, measurer.measure(if (wrap) "\n" else "", style = style).size.height.toDp()) }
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
                val naturalAlbum = folderType.width(sample.album)
                val naturalSong = songType.width(sample.song)
                val fitsOne = maxOf(minimum, naturalAlbum) + maxOf(minimum, naturalSong) <= room
                val albumWant = maxOf(minimum, if (fitsOne) naturalAlbum else folderType.needed(sample.albumBreak))
                val songWant = maxOf(minimum, if (fitsOne) naturalSong else songType.needed(sample.songBreak))
                val even = minOf(albumWant, maxOf(room - songWant, room / 2))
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
                        studyName(folderType, sample.album, sample.albumBreak, albumWidth, true, full, height)
                        Text("/", style = style, color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.width(with(density) { separator.toDp() }), textAlign = androidx.compose.ui.text.style.TextAlign.Center)
                        studyName(songType, sample.song, sample.songBreak, songWidth, false, full, height)
                    }
                }
            }
        }
    }
}

@Composable
private fun studyName(type: StudyType, text: String, split: String, room: Int, folder: Boolean, fill: Boolean,
    height: androidx.compose.ui.unit.Dp) {
    val lines = remember(type, text, room, fill, split) { type.fit(text, split, room, fill) }
    val ink = if (folder) MaterialTheme.colorScheme.onSurfaceVariant else MaterialTheme.colorScheme.onSurface
    val width = with(LocalDensity.current) { room.toDp() }
    Column(Modifier.width(width).height(height), verticalArrangement = Arrangement.Center) {
        lines.forEach { part ->
            Text(part, style = type.style, color = ink, softWrap = false, maxLines = 1,
                onTextLayout = { result ->
                    Log.i(STUDY_LOG, "line=$part room=$room draw=${result.size.width} overflow=${result.didOverflowWidth}")
                })
        }
    }
}
