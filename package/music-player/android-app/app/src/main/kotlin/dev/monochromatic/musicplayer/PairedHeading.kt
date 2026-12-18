package dev.monochromatic.musicplayer

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.wrapContentSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.text
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.HEADING_MAX_LINES
import dev.monochromatic.musicplayer.core.compactHeading
import dev.monochromatic.musicplayer.core.headingTarget

/** The two former 4 dp paddings now measure from the visible marks on either side of the slash. */
private val HEADING_GAP = 8.dp

/** Draw separate lines on the slash baseline, independent of the CJK fallback font's line box. */
@Composable
private fun headingGlyphs(plan: HeadingLayout, style: TextStyle, start: Int, height: Int) {
    val centerBaseline = (height - plan.pitch) / 2 + plan.baseline
    HeadingFace.entries.forEach { face ->
        val column = plan.columns[face.ordinal]
        val ink = if (face == HeadingFace.Title) MaterialTheme.colorScheme.onSurface
            else MaterialTheme.colorScheme.onSurfaceVariant
        column.forEachIndexed { index, line ->
            val shift = if (column.size == 1) 0 else index * plan.pitch - plan.pitch / 2
            Text(
                text = line.value,
                style = style.forHeading(face),
                color = ink,
                maxLines = 1,
                softWrap = false,
                modifier = Modifier
                    .offset { IntOffset(start + line.origin, centerBaseline + shift - line.baseline) }
                    .wrapContentSize(align = Alignment.TopStart, unbounded = true)
                    .testTag("deck-heading-$face"),
            )
        }
    }
}

/** Keep one semantic name and one action, however many visible fragments the solver emitted. */
@Composable
private fun headingAction(
    original: String,
    label: String,
    click: (() -> Unit)?,
    target: IntRange,
    height: Dp,
) {
    if (target.isEmpty() || original.isEmpty()) return
    val width = with(LocalDensity.current) { (target.last - target.first + 1).toDp() }
    val position = Modifier
        .offset { IntOffset(target.first, 0) }
        .width(width)
        .height(height)
        .semantics { text = AnnotatedString(original) }
    Box(
        modifier = if (click == null) position else position
            .focusRing(RectangleShape)
            .clickable(onClickLabel = label, role = Role.Button, onClick = click),
    )
}

/**
 * Reserve the full line budget independent of the selected track. Leave the outer inset
 * available to the hit target of a short name. Only the painted text uses the narrower area.
 */
@Composable
internal fun pairedHeading(
    folder: String,
    title: String,
    inset: Dp,
    minimum: Dp,
    onRevealFolder: (() -> Unit)?,
    onRevealPlaying: (() -> Unit)?,
) {
    val density = LocalDensity.current
    val typography = MaterialTheme.typography
    val style = if (compactHeading(density.fontScale)) typography.titleSmall else typography.titleMedium
    val measurer = rememberTextMeasurer()
    val height = remember(density, style, measurer, minimum) {
        val sample = measurer.measure("\n".repeat(HEADING_MAX_LINES - 1), style = style)
        with(density) { maxOf(minimum, sample.size.height.toDp()) }
    }
    CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
        BoxWithConstraints(modifier = Modifier.fillMaxWidth().height(height)) {
            val total = constraints.maxWidth
            val start = with(density) { inset.roundToPx() }
            val available = (total - 2 * start).coerceAtLeast(0)
            if (available == 0 || (title.isEmpty() && folder.isEmpty())) return@BoxWithConstraints
            val em = with(density) { style.fontSize.toPx() }
            val gap = with(density) { HEADING_GAP.roundToPx() }
            val plan = remember(folder, title, available, em, gap, style, measurer) {
                HeadingMetrics(measurer, style, em, available).fit(folder, title, gap)
            }
            val separator = plan.columns[HeadingFace.Separator.ordinal].firstOrNull()
            val targetWidth = with(density) { minimum.roundToPx() }
            val headingHeight = constraints.maxHeight
            // Screen readers get the full names on the actions, not the shortened visual lines.
            Box(Modifier.matchParentSize().clearAndSetSemantics { }) {
                headingGlyphs(plan, style, start, headingHeight)
            }
            for (face in listOf(HeadingFace.Folder, HeadingFace.Title)) {
                val column = plan.columns[face.ordinal]
                if (column.isEmpty()) continue
                val first = face == HeadingFace.Folder
                val left = if (first || separator == null) 0 else start + separator.right
                val right = if (!first || separator == null) total else start + separator.left
                val target = headingTarget(
                    start + column.minOf { it.left }, start + column.maxOf { it.right },
                    left, right, targetWidth,
                )
                headingAction(
                    original = if (first) folder else title,
                    label = if (first) "Show folder of playing track" else "Show playing track",
                    click = if (first) onRevealFolder else onRevealPlaying,
                    target = target,
                    height = height,
                )
            }
        }
    }
}
