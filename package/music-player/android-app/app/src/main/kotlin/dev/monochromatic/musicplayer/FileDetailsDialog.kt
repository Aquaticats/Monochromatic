// The row's file facts outlive the menu that requested them and disappear with the dialog.
package dev.monochromatic.musicplayer

// What: Arrangement comes from androidx.compose.foundation.layout.
// Why: Space groups, rows and values consistently without making text heights fixed.
import androidx.compose.foundation.layout.Arrangement
// What: Column comes from androidx.compose.foundation.layout.
// Why: Stack long values below their labels over the full width.
import androidx.compose.foundation.layout.Column
// What: Row comes from androidx.compose.foundation.layout.
// Why: Put ordinary labels and values side by side.
import androidx.compose.foundation.layout.Row
// What: fillMaxHeight comes from androidx.compose.foundation.layout.
// Why: A slow read opens the dialog as tall as the window allows so filling rows moves nothing.
import androidx.compose.foundation.layout.fillMaxHeight
// What: fillMaxWidth comes from androidx.compose.foundation.layout.
// Why: Give every row the width of the dialog body.
import androidx.compose.foundation.layout.fillMaxWidth
// What: padding comes from androidx.compose.foundation.layout.
// Why: Give small group headings quiet room above them.
import androidx.compose.foundation.layout.padding
// What: sizeIn comes from androidx.compose.foundation.layout.
// Why: Keep the Close target large enough for a finger.
import androidx.compose.foundation.layout.sizeIn
// What: LazyColumn comes from androidx.compose.foundation.lazy.
// Why: Scroll one list of every row and keep its place while levels arrive.
import androidx.compose.foundation.lazy.LazyColumn
// What: rememberLazyListState comes from androidx.compose.foundation.lazy.
// Why: Keep the reading position while the playback level row changes.
import androidx.compose.foundation.lazy.rememberLazyListState
// What: AlertDialog comes from androidx.compose.material3.
// Why: Keep Back, focus and outside presses within a modal window.
import androidx.compose.material3.AlertDialog
// What: HorizontalDivider comes from androidx.compose.material3.
// Why: Separate the file name and folder from its groups.
import androidx.compose.material3.HorizontalDivider
// What: MaterialTheme comes from androidx.compose.material3.
// Why: Follow the player's active colors and theme text sizes.
import androidx.compose.material3.MaterialTheme
// What: Text comes from androidx.compose.material3.
// Why: Draw file values literally, including punctuation and long names.
import androidx.compose.material3.Text
// What: TextButton comes from androidx.compose.material3.
// Why: Provide the explicit Close action in the fixed footer.
import androidx.compose.material3.TextButton
// What: Composable comes from androidx.compose.runtime.
// Why: Refresh the dialog when a measurement arrives.
import androidx.compose.runtime.Composable
// What: DisposableEffect comes from androidx.compose.runtime.
// Why: Release the native facts when the dialog leaves even if a read never finished.
import androidx.compose.runtime.DisposableEffect
// What: LaunchedEffect comes from androidx.compose.runtime.
// Why: Tie the provider request and short wait to this dialog's lifetime.
import androidx.compose.runtime.LaunchedEffect
// What: getValue comes from androidx.compose.runtime.
// Why: Read the latest state when Compose draws the popup.
import androidx.compose.runtime.getValue
// What: mutableStateOf comes from androidx.compose.runtime.
// Why: Refresh the facts and slow state without recreating the dialog.
import androidx.compose.runtime.mutableStateOf
// What: remember comes from androidx.compose.runtime.
// Why: Keep one result for each inspected file.
import androidx.compose.runtime.remember
// What: setValue comes from androidx.compose.runtime.
// Why: Publish the completed read to Compose.
import androidx.compose.runtime.setValue
// What: Modifier comes from androidx.compose.ui.
// Why: Apply sizing and scrolling only to the relevant controls.
import androidx.compose.ui.Modifier
// What: LocalContext comes from androidx.compose.ui.platform.
// Why: Use the player's existing library access.
import androidx.compose.ui.platform.LocalContext
// What: TextAlign comes from androidx.compose.ui.text.style.
// Why: Keep ordinary values aligned at the end when they wrap.
import androidx.compose.ui.text.style.TextAlign
// What: dp comes from androidx.compose.ui.unit.
// Why: Match spacing across display densities.
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.FileFactGroup
import dev.monochromatic.musicplayer.core.FileFactRow
import dev.monochromatic.musicplayer.core.TrackFileInfo
import dev.monochromatic.musicplayer.core.TrackMeasure
import dev.monochromatic.musicplayer.core.fileDetailRows
import dev.monochromatic.musicplayer.core.fileDetailsFolder
import dev.monochromatic.musicplayer.core.trackFileNameOf
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext

/** How long the dialog waits for a file that answers quickly before appearing with the reading line (D188). */
private const val FILE_DETAILS_OPEN_WAIT_MS: Long = 150L

/** What the tall dialog says while a slow drive is still being read (D188). */
private const val FILE_DETAILS_READING_TEXT: String = "Reading the file…"

/**
 * What: A Compose content lambda draws the inspected track as one scrolling list of groups (D188) in a modal window.
 * Why: The listener can read every tag and fact, keep reading while playback advances, and dismiss during a slow read.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const fileDetailsDialog = (track, measure, onDismiss) => {
 *   const info = useFileInfo(track);
 *   return <Dialog onClose={onDismiss} groups={fileDetailRows(info, measure)} />;
 * }
 * ```
 */
internal val fileDetailsDialog: @Composable (Track, TrackMeasure?, () -> Unit) -> Unit = { track, measure, onDismiss ->
    /** Context holding the existing library grant. */
    val context = LocalContext.current
    /** File facts for this row only, initially pending even if a different row just finished loading. */
    var info: TrackFileInfo? by remember(track) { mutableStateOf(null) }
    /** Whether the short wait passed without an answer, so the dialog opened tall and stays that height. */
    var openedTall: Boolean by remember(track) { mutableStateOf(false) }
    // Leaving the composition cancels the handoff and closes a handle the read finished while cancelling.
    LaunchedEffect(track) {
        /** Loaded facts not yet handed to the dialog state, so a cancelled read can release them. */
        var loaded: TrackFileInfo? = null
        try {
            withContext(Dispatchers.IO) {
                loaded = readTrackFileInfo(context, track)
            }
            info = loaded
            loaded = null
        } finally {
            loaded?.close()
        }
    }
    // A short moment lets ordinary storage answer before the dialog opens, as D188 asks.
    LaunchedEffect(track) {
        delay(FILE_DETAILS_OPEN_WAIT_MS)
        if (info == null) {
            openedTall = true
        }
    }
    // The descriptor is already closed; the native facts handle lives until this dialog leaves.
    DisposableEffect(track) {
        onDispose {
            info?.close()
        }
    }
    /** Finished D188 groups for the current app-known values; recomputed when a level arrives. */
    val groups: List<FileFactGroup> = remember(info, measure) { fileDetailRows(info, measure) }
    if (openedTall || info != null) {
        AlertDialog(
            onDismissRequest = onDismiss,
            modifier = if (openedTall) Modifier.fillMaxHeight() else Modifier,
            title = { Text("File details") },
            confirmButton = {
                // Keep the dismiss control outside the scrolling text.
                TextButton(onClick = onDismiss, modifier = Modifier.sizeIn(minWidth = 48.dp, minHeight = 48.dp)) {
                    Text("Close")
                }
            },
            text = {
                /** One scrolling list keeps the place while only the playback level row changes. */
                val listState = rememberLazyListState()
                LazyColumn(
                    state = listState,
                    modifier = Modifier.fillMaxWidth().then(if (openedTall) Modifier.fillMaxHeight() else Modifier),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    item(key = "file-name") {
                        Text(
                            text = trackFileNameOf(track.displayPath),
                            style = MaterialTheme.typography.titleMedium,
                            color = MaterialTheme.colorScheme.onSurface,
                        )
                    }
                    item(key = "file-folder") {
                        Text(
                            text = fileDetailsFolder(track.displayPath),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    item(key = "file-divider") {
                        HorizontalDivider()
                    }
                    if (info == null) {
                        item(key = "reading-file") {
                            Text(
                                text = FILE_DETAILS_READING_TEXT,
                                style = MaterialTheme.typography.bodyMedium,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    } else {
                        for ((groupIndex, group) in groups.withIndex()) {
                            if (group.heading.isNotEmpty()) {
                                item(key = "group-$groupIndex-heading") {
                                    Text(
                                        text = group.heading,
                                        style = MaterialTheme.typography.labelMedium,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                        modifier = Modifier.padding(top = 8.dp),
                                    )
                                }
                            }
                            for ((rowIndex, row) in group.rows.withIndex()) {
                                item(key = "group-$groupIndex-row-$rowIndex") {
                                    fileFactRow(row)
                                }
                            }
                        }
                    }
                }
            },
        )
    }
}

/** Draws one finished row: side by side, or a long text below its label over the whole width. */
@Composable
private fun fileFactRow(row: FileFactRow) {
    if (row.standsBelowItsLabel) {
        Column(Modifier.fillMaxWidth()) {
            Text(
                text = row.label,
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Text(
                text = row.value,
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurface,
            )
        }
    } else {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Text(
                text = row.label,
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.weight(1f),
            )
            Text(
                text = row.value,
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurface,
                textAlign = TextAlign.End,
                modifier = Modifier.weight(1f),
            )
        }
    }
}
