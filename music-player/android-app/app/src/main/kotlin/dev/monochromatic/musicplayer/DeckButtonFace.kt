//! What the round button shows (D162): one target of four quarters, album and track above, status and mode below.
package dev.monochromatic.musicplayer

// What:     `android.icu.text.BreakIterator` finds the borders between characters as a reader sees them (Unicode
//           "grapheme clusters", UAX #29). Its sibling `java.text.BreakIterator` follows the JDK's older rules.
// Why:      A family emoji or a letter with combining marks must count as one first character.
//
// In TS you'd write (pseudocode):
// ```ts
// const segmenter = new Intl.Segmenter(undefined, { granularity: 'grapheme' });
// ```
import android.icu.text.BreakIterator
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.wrapContentSize
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.monochromatic.musicplayer.core.DeckButtonValues
import dev.monochromatic.musicplayer.core.DeckStatus
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.core.deckLetterSizeDp
import dev.monochromatic.musicplayer.core.deckStatus

/** Share of a quarter by which the composite mode icon sits low, as the shared description has it. */
private const val FOLDER_SHUFFLE_DROP: Float = 0.04f

/** Shown for a name that is empty. */
private const val EN_DASH: String = "\u2013"

/** Side of one quarter's square. */
private val QUARTER_BOX: Dp = DeckButtonValues.QUARTER_DP.dp

/**
 * Code points that draw nothing although they are neither spaces nor control characters.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const INVISIBLE = new Set([0x200B, /* .. */ 0x200F, 0x2060, 0xFEFF]);
 * ```
 */
private val INVISIBLE: Set<Int> = (0x200B..0x200F).toSet() + setOf(0x2060, 0xFEFF)

/**
 * The first character of [text] that shows something, or an empty string. No case change.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function firstShownCharacter(text: string): string
 * ```
 */
internal fun firstShownCharacter(text: String): String {
    /** Cursor over the character borders of the text. */
    val borders: BreakIterator = BreakIterator.getCharacterInstance()
    borders.setText(text)
    /** Where the cluster being looked at begins. */
    var start: Int = borders.first()
    /** Where that cluster ends. */
    var end: Int = borders.next()
    // What:     `BreakIterator.DONE` is the value `next()` returns after the last border.
    while (end != BreakIterator.DONE) {
        /** One character as a reader sees it, which may be several code points. */
        val cluster: String = text.substring(start, end)
        // What:     `codePoints()` walks whole Unicode characters; `allMatch` is TS's `every`.
        /** True when the cluster shows nothing. */
        val blank: Boolean = cluster.codePoints().allMatch { point ->
            Character.isWhitespace(point) || Character.isSpaceChar(point) ||
                Character.isISOControl(point) || point in INVISIBLE
        }
        if (!blank) {
            return cluster
        }
        start = end
        end = borders.next()
    }
    return ""
}

/**
 * What:     `data class DeckFace(..)` is the record of everything the button shows.
 * Why:      The stage draws the button from one value, built from the same model the deck is drawn from.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type DeckFace = { folder: string; title: string; status: DeckStatus; mode: PlaybackMode };
 * ```
 */
data class DeckFace(val folder: String, val title: String, val status: DeckStatus, val mode: PlaybackMode)

/** What the button shows for [deck], with [failed] saying the last track asked for did not open. */
internal fun deckFaceOf(deck: TransportDeckModel, failed: Boolean): DeckFace = DeckFace(
    folder = deck.folderLabel,
    title = deck.title,
    status = deckStatus(
        hasTracks = deck.enabled,
        outputMissing = deck.outputMissing,
        failed = failed,
        chosen = deck.title.isNotEmpty(),
        playing = deck.playing,
    ),
    mode = deck.mode,
)

/** The status glyph of [status]. */
private fun statusIcon(status: DeckStatus): ImageVector = when (status) {
    DeckStatus.PLAYING -> DECK_PLAYING_ICON
    DeckStatus.PAUSED -> DECK_PAUSED_ICON
    DeckStatus.NOTHING_CHOSEN -> DECK_NOTHING_CHOSEN_ICON
    DeckStatus.NO_TRACKS -> DECK_NO_TRACKS_ICON
    DeckStatus.NO_SOUND_OUTPUT -> DECK_NO_OUTPUT_ICON
    DeckStatus.CANNOT_BE_PLAYED -> DECK_FAILED_ICON
}

/** The four quarters, with nothing between them; the disc under them is drawn by the stage. */
@Composable
internal fun deckButtonQuarters(face: DeckFace) {
    /** Colour of everything on the secondary container. */
    val content: Color = MaterialTheme.colorScheme.onSecondaryContainer
    /** Distance of a quarter's centre from the disc's centre. */
    val shift: Dp = (DeckButtonValues.QUARTER_GAP_DP + DeckButtonValues.QUARTER_DP / 2).dp
    // What:     `clearAndSetSemantics { }` hides the children from screen readers.
    // Why:      The button is one target that says one sentence, not two letters and two pictures.
    Box(modifier = Modifier.fillMaxSize().clearAndSetSemantics { }, contentAlignment = Alignment.Center) {
        // `offset` mirrors x in a right-to-left layout, so the album stays at the start of the reading order.
        quarterLetter(name = face.folder, color = content, x = -shift, y = -shift)
        quarterLetter(name = face.title, color = content, x = shift, y = -shift)
        quarterIcon(
            icon = statusIcon(face.status),
            color = if (face.status == DeckStatus.CANNOT_BE_PLAYED) MaterialTheme.colorScheme.error else content,
            x = -shift,
            y = shift,
        )
        modeQuarter(mode = face.mode, color = content, x = shift, y = shift)
    }
}

/** One letter quarter: the first character of [name], in a catalog size (D161). */
@Composable
private fun quarterLetter(name: String, color: Color, x: Dp, y: Dp) {
    /** First character that shows something, or empty. */
    val character: String = firstShownCharacter(name)
    /** What the quarter draws: the character, or a dash for no name. */
    val shown: String = character.ifEmpty { EN_DASH }
    /** Type style the letter starts from, before it is fitted. */
    val large: TextStyle = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold)
    // What:     `rememberTextMeasurer()` measures text before it is drawn, like a canvas `measureText`.
    // Why:      The size depends on how wide this character is, so a very wide one still fits its quarter.
    /** Width of the letter at that style, in pixels. */
    val measured: Int = rememberTextMeasurer().measure(shown, large).size.width
    // What:     `with(density) { }` lets `sp` and `dp` values turn themselves into one another.
    /** Letter size that fits the quarter at this text scale. */
    val size: TextUnit = with(LocalDensity.current) {
        deckLetterSizeDp(
            widthPerSize = measured / large.fontSize.toPx(),
            scaledDp = { sp -> sp.sp.toDp().value },
        ).dp.toSp()
    }
    Box(modifier = Modifier.offset(x, y).size(QUARTER_BOX), contentAlignment = Alignment.Center) {
        Text(
            text = shown,
            style = large.copy(fontSize = size, lineHeight = size),
            color = if (character.isEmpty()) color.copy(alpha = DeckButtonValues.EMPTY_ALPHA) else color,
            maxLines = 1,
            softWrap = false,
            // The line may stand a little past the square; the ink does not.
            modifier = Modifier.wrapContentSize(unbounded = true),
        )
    }
}

/** One icon quarter. */
@Composable
private fun quarterIcon(icon: ImageVector, color: Color, x: Dp, y: Dp) {
    Icon(
        imageVector = icon,
        contentDescription = null,
        tint = color,
        modifier = Modifier.offset(x, y).size(DeckButtonValues.QUARTER_DP.dp),
    )
}

/** The mode quarter. Shuffling one folder is the folder with the shuffle mark inside at half size. */
@Composable
private fun modeQuarter(mode: PlaybackMode, color: Color, x: Dp, y: Dp) {
    when (mode) {
        PlaybackMode.REPEAT -> quarterIcon(icon = DECK_REPEAT_ONE_ICON, color = color, x = x, y = y)
        PlaybackMode.IN_ORDER -> quarterIcon(icon = DECK_IN_ORDER_ICON, color = color, x = x, y = y)
        PlaybackMode.SHUFFLE_ALL -> quarterIcon(icon = DECK_SHUFFLE_ICON, color = color, x = x, y = y)
        PlaybackMode.SHUFFLE_PAGE -> {
            quarterIcon(icon = DECK_FOLDER_ICON, color = color, x = x, y = y)
            Icon(
                imageVector = DECK_SHUFFLE_ICON,
                contentDescription = null,
                tint = color,
                modifier = Modifier
                    .offset(x, y + (DeckButtonValues.QUARTER_DP * FOLDER_SHUFFLE_DROP).dp)
                    .size((DeckButtonValues.QUARTER_DP / 2).dp),
            )
        }
    }
}
