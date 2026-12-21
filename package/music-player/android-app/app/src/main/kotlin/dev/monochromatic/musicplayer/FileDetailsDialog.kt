// The row's file facts outlive the menu that requested them and disappear with the dialog.
package dev.monochromatic.musicplayer

// What: Arrangement comes from androidx.compose.foundation.layout.
// Why: Space the facts consistently without making the text heights fixed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Arrangement } from "androidx/compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Arrangement
// What: Column comes from androidx.compose.foundation.layout.
// Why: Stack the file name, folder and facts in reading order.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Column } from "androidx/compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Column
// What: Row comes from androidx.compose.foundation.layout.
// Why: Align each value with its label.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Row } from "androidx/compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Row
// What: fillMaxWidth comes from androidx.compose.foundation.layout.
// Why: Give each fact the width of the dialog body.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxWidth } from "androidx/compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.fillMaxWidth
// What: sizeIn comes from androidx.compose.foundation.layout.
// Why: Keep the Close target large enough for a finger.
//
// In TS you'd write (pseudocode):
// ```ts
// import { sizeIn } from "androidx/compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.sizeIn
// What: rememberScrollState comes from androidx.compose.foundation.
// Why: Keep the reading position as the peak arrives.
//
// In TS you'd write (pseudocode):
// ```ts
// import { rememberScrollState } from "androidx/compose/foundation";
// ```
import androidx.compose.foundation.rememberScrollState
// What: verticalScroll comes from androidx.compose.foundation.
// Why: Allow long paths and large text to scroll inside the dialog.
//
// In TS you'd write (pseudocode):
// ```ts
// import { verticalScroll } from "androidx/compose/foundation";
// ```
import androidx.compose.foundation.verticalScroll
// What: AlertDialog comes from androidx.compose.material3.
// Why: Keep Back, focus and outside presses within a modal window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AlertDialog } from "androidx/compose/material3";
// ```
import androidx.compose.material3.AlertDialog
// What: HorizontalDivider comes from androidx.compose.material3.
// Why: Separate the file location from its audio facts.
//
// In TS you'd write (pseudocode):
// ```ts
// import { HorizontalDivider } from "androidx/compose/material3";
// ```
import androidx.compose.material3.HorizontalDivider
// What: MaterialTheme comes from androidx.compose.material3.
// Why: Follow the player's active colors and type.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from "androidx/compose/material3";
// ```
import androidx.compose.material3.MaterialTheme
// What: Text comes from androidx.compose.material3.
// Why: Draw file values literally, including punctuation and long names.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Text } from "androidx/compose/material3";
// ```
import androidx.compose.material3.Text
// What: TextButton comes from androidx.compose.material3.
// Why: Provide an explicit Close action in the fixed footer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextButton } from "androidx/compose/material3";
// ```
import androidx.compose.material3.TextButton
// What: Composable comes from androidx.compose.runtime.
// Why: Allow the dialog to refresh when a measurement arrives.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from "androidx/compose/runtime";
// ```
import androidx.compose.runtime.Composable
// What: LaunchedEffect comes from androidx.compose.runtime.
// Why: Tie the provider request to this dialog's lifetime.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LaunchedEffect } from "androidx/compose/runtime";
// ```
import androidx.compose.runtime.LaunchedEffect
// What: getValue comes from androidx.compose.runtime.
// Why: Read the latest result when Compose draws the popup.
//
// In TS you'd write (pseudocode):
// ```ts
// import { getValue } from "androidx/compose/runtime";
// ```
import androidx.compose.runtime.getValue
// What: mutableStateOf comes from androidx.compose.runtime.
// Why: Refresh the facts without recreating the dialog.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from "androidx/compose/runtime";
// ```
import androidx.compose.runtime.mutableStateOf
// What: remember comes from androidx.compose.runtime.
// Why: Keep a separate result for each inspected file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { remember } from "androidx/compose/runtime";
// ```
import androidx.compose.runtime.remember
// What: setValue comes from androidx.compose.runtime.
// Why: Publish the completed read to Compose.
//
// In TS you'd write (pseudocode):
// ```ts
// import { setValue } from "androidx/compose/runtime";
// ```
import androidx.compose.runtime.setValue
// What: Modifier comes from androidx.compose.ui.
// Why: Apply sizing and scrolling only to the relevant controls.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from "androidx/compose/ui";
// ```
import androidx.compose.ui.Modifier
// What: LocalContext comes from androidx.compose.ui.platform.
// Why: Use the player's existing library access.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalContext } from "androidx/compose/ui/platform";
// ```
import androidx.compose.ui.platform.LocalContext
// What: TextAlign comes from androidx.compose.ui.text.style.
// Why: Keep values aligned when a long one wraps.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextAlign } from "androidx/compose/ui/text/style";
// ```
import androidx.compose.ui.text.style.TextAlign
// What: dp comes from androidx.compose.ui.unit.
// Why: Match spacing across display densities.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from "androidx/compose/ui/unit";
// ```
import androidx.compose.ui.unit.dp
// What: TrackFileInfo comes from dev.monochromatic.musicplayer.core.
// Why: Preserve partial results from the file provider.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackFileInfo } from "dev/monochromatic/musicplayer/core";
// ```
import dev.monochromatic.musicplayer.core.TrackFileInfo
// What: TrackMeasure comes from dev.monochromatic.musicplayer.core.
// Why: Use the analysis for the inspected URI.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackMeasure } from "dev/monochromatic/musicplayer/core";
// ```
import dev.monochromatic.musicplayer.core.TrackMeasure
// What: fileDetailRows comes from dev.monochromatic.musicplayer.core.
// Why: Keep formatting and placeholders consistent.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fileDetailRows } from "dev/monochromatic/musicplayer/core";
// ```
import dev.monochromatic.musicplayer.core.fileDetailRows
// What: fileDetailsFolder comes from dev.monochromatic.musicplayer.core.
// Why: Display every folder in the library path.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fileDetailsFolder } from "dev/monochromatic/musicplayer/core";
// ```
import dev.monochromatic.musicplayer.core.fileDetailsFolder
// What: trackFileNameOf comes from dev.monochromatic.musicplayer.core.
// Why: Show the original filename including its extension.
//
// In TS you'd write (pseudocode):
// ```ts
// import { trackFileNameOf } from "dev/monochromatic/musicplayer/core";
// ```
import dev.monochromatic.musicplayer.core.trackFileNameOf
// What: Dispatchers comes from kotlinx.coroutines.
// Why: Run provider calls away from the UI thread.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Dispatchers } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.Dispatchers
// What: withContext comes from kotlinx.coroutines.
// Why: Return to the dialog only if it is still present.
//
// In TS you'd write (pseudocode):
// ```ts
// import { withContext } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.withContext

/**
 * What: A Compose content lambda draws the inspected track in a modal window with a scrolling body.
 * Why: The listener can keep reading while playback advances and dismiss even during a slow read.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const fileDetailsDialog = (track, measure, onDismiss) => {
 *   const info = useFileInfo(track);
 *   return <Dialog onClose={onDismiss} rows={fileDetailRows(info, measure)} />;
 * }
 * ```
 */
internal val fileDetailsDialog: @Composable (Track, TrackMeasure?, () -> Unit) -> Unit = { track, measure, onDismiss ->
    /** Context holding the existing library grant. */
    val context = LocalContext.current
    /** File facts for this row only, initially pending even if a different row just finished loading. */
    var info: TrackFileInfo? by remember(track) { mutableStateOf(null) }
    // Leaving the composition cancels the handoff from the worker to the dialog.
    LaunchedEffect(track) {
        info = withContext(Dispatchers.IO) { readTrackFileInfo(context, track) }
    }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("File details") },
        confirmButton = {
            // Keep the dismiss control outside the scrolling text.
            TextButton(onClick = onDismiss, modifier = Modifier.sizeIn(minWidth = 48.dp, minHeight = 48.dp)) {
                Text("Close")
            }
        },
        text = {
            // A long file name or folder can wrap to as many lines as it needs.
            Column(
                modifier = Modifier.verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Text(
                    text = trackFileNameOf(track.displayPath),
                    style = MaterialTheme.typography.titleMedium,
                    color = MaterialTheme.colorScheme.onSurface,
                )
                Text(fileDetailsFolder(track.displayPath))
                HorizontalDivider()
                // Split the width to leave space for a value that wraps at a large font scale.
                for ((label, value) in fileDetailRows(info, measure)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        Text(label, modifier = Modifier.weight(1f))
                        Text(
                            text = value,
                            modifier = Modifier.weight(1f),
                            color = MaterialTheme.colorScheme.onSurface,
                            textAlign = TextAlign.End,
                        )
                    }
                }
            }
        },
    )
}
