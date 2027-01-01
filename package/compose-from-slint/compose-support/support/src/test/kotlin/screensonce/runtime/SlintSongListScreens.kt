// What: draws the player's song-list shape with invented songs over SlintListView and SlintBoxLayout.
// Why: the numeric test holds the drawn rows, the playing bar, the second line and a tap to play against Slint's own
// drawing of the same list cut down from the player's track pane.
package screensonce.runtime

// What: `androidx.compose.foundation.background` fills the playing row and the bar.
// Why: the current row and its 4 px bar are visible channels on the drawn screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.clickable` gives a track row its tap and keyboard activation.
// Why: a listener taps a song to play it, and the same row is a focus stop.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clickable } from '@compose/foundation';
// ```
import androidx.compose.foundation.clickable
// What: `androidx.compose.foundation.layout.Box`, `fillMaxHeight`, `fillMaxSize`, `fillMaxWidth` and `width` place rows, cells and the bar.
// Why: the bar sits over the row at its leading edge and a text cell fills its solved rectangle; `matchParentSize` is a BoxScope member.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxHeight, fillMaxSize, fillMaxWidth, width } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.width
// What: `androidx.compose.material3.Text` draws each line of a song row.
// Why: real text measures and draws on Compose, not a stand-in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Text } from '@compose/material3';
// ```
import androidx.compose.material3.Text
// What: `androidx.compose.runtime.Composable` marks the screen drawing function.
// Why: the test calls it from inside the Compose content.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `androidx.compose.ui.AbsoluteAlignment` places the playing bar at the physical left or right edge.
// Why: a right-to-left device puts the bar on the right edge, independent of Compose's own direction resolution.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AbsoluteAlignment } from '@compose/ui';
// ```
import androidx.compose.ui.AbsoluteAlignment
// What: `androidx.compose.ui.Modifier` configures rows, text and test tags.
// Why: geometry, backgrounds, semantics and tags attach through modifiers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` holds the invented row colors.
// Why: the drawn picture check reads the bar and current-row pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.platform.testTag` names each drawn row, title, line and bar.
// Why: the test compares each named element's bounds with Slint's measured numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.semantics` gives each row one spoken label, its state and its item place.
// Why: a screen reader reads one row as "title, second line" and hears "Current track" on the playing row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CollectionItemInfo, Role, clearAndSetSemantics, collectionItemInfo, contentDescription, semantics, stateDescription } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.CollectionItemInfo
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.collectionItemInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
// What: `androidx.compose.ui.text.font.FontWeight` sets the bold playing title and medium header title.
// Why: the playing title is bold in the player's list and the heading is medium.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FontWeight } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.font.FontWeight
// What: `androidx.compose.ui.text.style.TextAlign` keeps Slint's physical left text alignment.
// Why: Slint text alignment stays physical when a row mirrors on a right-to-left device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextAlign } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.style.TextAlign
// What: `androidx.compose.ui.text.style.TextOverflow` ends a cut name in an ellipsis.
// Why: the fixture names cut at two lines with an ellipsis.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextOverflow } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.style.TextOverflow
// What: `androidx.compose.ui.unit.dp` and `sp` set logical sizes and text sizes.
// Why: Slint logical pixels and mdpi dp are equal in these tests and text scales with the font scale.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// What: `data class SongListRow` is one invented row of the numeric song list.
// Why: the fixture, the Compose screen and the test read the same invented songs.
//
// In TS you'd write (pseudocode):
// ```ts
// type SongListRow = { kind: number; title: string; supporting: string; current: boolean; index: number };
// ```
internal data class SongListRow(
    // 1 for a subfolder heading, 0 for a playable song.
    val kind: Int,
    // The name on the first line, wrapping onto a second line when it is long.
    val title: String,
    // The count line of a heading or the second line of a song.
    val supporting: String,
    // Whether a song is the playing track.
    val current: Boolean,
    // The library index a tap plays.
    val index: Int,
)

// What: `playerSongListRows` holds the invented songs the fixture draws.
// Why: Slint's measurements and the Compose screen must show the same words.
//
// In TS you'd write (pseudocode):
// ```ts
// const playerSongListRows = [
//   { kind: 1, title: 'Harbour Songs', supporting: '3 tracks', current: false, index: -1 },
//   ...
// ];
// ```
internal val playerSongListRows: List<SongListRow> = listOf(
    SongListRow(kind = 1, title = "Harbour Songs", supporting = "3 tracks", current = false, index = -1),
    SongListRow(kind = 0, title = "Paper Harbour", supporting = "2:10", current = false, index = 1),
    SongListRow(kind = 0, title = "Moss and Lantern", supporting = "3:45", current = true, index = 2),
    SongListRow(
        kind = 0,
        title = "The Long Lantern Beneath the Harbour Bridge",
        supporting = "4:02",
        current = false,
        index = 3,
    ),
)

// What: `@Composable fun DrawPlayerSongList` draws the invented song list over SlintListView.
// Why: the numeric test measures rows, titles, lines and the playing bar, and taps a row to play it.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawPlayerSongList(metrics, listState, rightToLeft, onPlay) {
//   SlintListView(state = listState, count = rows.length, key = { rows[it].index }, verticalScrollbarPolicy = AlwaysOff) { row -> SongRowContent(song) }
// }
// ```
@Composable
internal fun DrawPlayerSongList(
    // The text metrics shared with the flexbox numeric screens.
    metrics: SlintTextMetrics,
    // The list state whose measured heights and scroll positions the test reads.
    listState: SlintListViewState,
    // Whether the device reads right to left.
    rightToLeft: Boolean,
    // The callback a tap on a song row invokes with its library index.
    onPlay: (Int) -> Unit,
) {
    SlintListView(
        state = listState,
        count = playerSongListRows.size,
        modifier = Modifier.fillMaxWidth().testTag("song-list"),
        key = { rowIndex -> playerSongListRows[rowIndex].index },
        verticalScrollbarPolicy = ScrollBarPolicy.AlwaysOff,
        horizontalScrollbarPolicy = ScrollBarPolicy.AlwaysOff,
    ) { rowIndex ->
        DrawPlayerSongRow(
            metrics = metrics,
            song = playerSongListRows[rowIndex],
            rowIndex = rowIndex,
            rightToLeft = rightToLeft,
            onPlay = onPlay,
        )
    }
}

// What: `@Composable fun DrawPlayerSongRow` draws one heading or song row with its bar and its spoken label.
// Why: each row's height comes from its measured text, and the playing row carries its bar and "Current track".
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawPlayerSongRow(metrics, song, rowIndex, rightToLeft, onPlay) { ... }
// ```
@Composable
private fun DrawPlayerSongRow(
    // The text metrics measuring both lines.
    metrics: SlintTextMetrics,
    // The invented row drawn.
    song: SongListRow,
    // The row's place among the drawn rows.
    rowIndex: Int,
    // Whether the device reads right to left.
    rightToLeft: Boolean,
    // The play callback of a track row.
    onPlay: (Int) -> Unit,
) {
    // A heading has no touch target and uses the heading style.
    val isTrack = song.kind == 0
    // The title's font size and weight follow the heading and playing-row rules.
    val titleSize = if (isTrack) 16f else 14f
    val titleWeight = if (!isTrack) 500 else if (song.current) 700 else 400
    // The title color follows the heading role or the on-surface role.
    val titleColor = if (isTrack) Color(0xFF101010) else Color(0xFF1B4F8A)
    // The spoken row label joins the title and the second line once.
    val label = if (song.supporting.isEmpty()) song.title else song.title + ", " + song.supporting
    // A track row is a focusable button-like item that plays the song; a heading is plain text.
    val rowModifier = Modifier
        .fillMaxWidth()
        .testTag("row-$rowIndex")
        .then(if (song.current) Modifier.background(Color(0xFFDDE8F5)) else Modifier)
        .then(
            if (isTrack) {
                Modifier.clickable(onClickLabel = "Play") { onPlay(song.index) }
            } else {
                Modifier
            },
        )
        .semantics(mergeDescendants = true) {
            if (isTrack) {
                contentDescription = label
                if (song.current) stateDescription = "Current track"
                collectionItemInfo = CollectionItemInfo(song.index, 1, 0, 1)
            }
        }
    Box(modifier = rowModifier) {
        // The two measured lines sit in the row's padding and spacing.
        SlintVerticalLayout(
            paddingLeft = 16f,
            paddingRight = 16f,
            paddingTop = if (isTrack) 12f else 16f,
            paddingBottom = if (isTrack) 12f else 4f,
            spacing = 2f,
            alignment = BoxAlignment.Start,
            rightToLeft = rightToLeft,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Cell(source = SlintText(metrics, song.title, titleSize, titleWeight, 0f, wrap = true)) {
                Box(modifier = Modifier.fillMaxSize().testTag("title-$rowIndex")) {
                    Text(
                        text = song.title,
                        color = titleColor,
                        fontSize = titleSize.sp,
                        fontWeight = FontWeight(titleWeight),
                        softWrap = true,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                        textAlign = TextAlign.Left,
                        modifier = Modifier.clearAndSetSemantics { },
                    )
                }
            }
            Cell(source = SlintText(metrics, song.supporting, 12f, 400, 0f, wrap = true)) {
                Box(modifier = Modifier.fillMaxSize().testTag("line-$rowIndex")) {
                    Text(
                        text = song.supporting,
                        color = Color(0xFF444444),
                        fontSize = 12.sp,
                        softWrap = true,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                        textAlign = TextAlign.Left,
                        modifier = Modifier.clearAndSetSemantics { },
                    )
                }
            }
        }
        // The playing track draws its 4 px bar over the row's leading edge.
        if (song.current) {
            Box(modifier = Modifier.matchParentSize()) {
                Box(
                    modifier = Modifier
                        .align(if (rightToLeft) AbsoluteAlignment.CenterRight else AbsoluteAlignment.CenterLeft)
                        .width(4.dp)
                        .fillMaxHeight()
                        .background(Color(0xFF1B4F8A))
                        .testTag("bar-$rowIndex"),
                )
            }
        }
    }
}
