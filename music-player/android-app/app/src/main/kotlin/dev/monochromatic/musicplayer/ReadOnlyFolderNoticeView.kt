// What:     `package dev.monochromatic.musicplayer` places the read-only folder Settings line beside the player's
//           other settings rows.
// Why:      The line is the only in-window sign of a folder that cannot be written; the message itself is a system
//           notification (D147).
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.foundation.background` paints the line's neutral surface.
// Why:      The line is information and no warning, so it uses the theme's high surface container color.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from "compose/foundation";
// ```
import androidx.compose.foundation.background
// What:     `import androidx.compose.foundation.layout.Row` places the title and the link side by side.
// Why:      The Settings line is one horizontal row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Row } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Row
// What:     `import androidx.compose.foundation.layout.Spacer` separates the line's text from its link.
// Why:      The two never touch even when the title wraps at a large text size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Spacer } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Spacer
// What:     `import androidx.compose.foundation.layout.defaultMinSize` keeps the link's target at least 48 by 48 dp.
// Why:      The accessibility floor applies to the Settings line's Learn more action too.
//
// In TS you'd write (pseudocode):
// ```ts
// import { defaultMinSize } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.defaultMinSize
// What:     `import androidx.compose.foundation.layout.padding` keeps the line clear of the page edges.
// Why:      The row matches the Settings page's 16 dp horizontal inset.
//
// In TS you'd write (pseudocode):
// ```ts
// import { padding } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.padding
// What:     `import androidx.compose.foundation.layout.width` sets the gap before the link.
// Why:      A fixed 8 dp gap keeps the text and action apart.
//
// In TS you'd write (pseudocode):
// ```ts
// import { width } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.width
// What:     `import androidx.compose.foundation.shape.RoundedCornerShape` gives the row the Settings group radius.
// Why:      The line sits among Settings rows and borrows their corner shape.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RoundedCornerShape } from "compose/foundation/shape";
// ```
import androidx.compose.foundation.shape.RoundedCornerShape
// What:     `import androidx.compose.material3.MaterialTheme` reads the theme's neutral surface and text colors.
// Why:      The line carries no warning color and uses the theme roles.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from "material3";
// ```
import androidx.compose.material3.MaterialTheme
// What:     `import androidx.compose.material3.Text` draws the line's title.
// Why:      The title is the notice's bold first line in normal weight.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Text } from "material3";
// ```
import androidx.compose.material3.Text
// What:     `import androidx.compose.material3.TextButton` draws the Learn more link.
// Why:      A stock text button owns its focus, hover and press states.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextButton } from "material3";
// ```
import androidx.compose.material3.TextButton
// What:     `import androidx.compose.runtime.Composable` marks the function that emits UI.
// Why:      The Settings line takes part in composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from "compose/runtime";
// ```
import androidx.compose.runtime.Composable
// What:     `import androidx.compose.ui.Alignment` centers the action vertically beside the text.
// Why:      The link sits at the row's vertical middle.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Alignment } from "compose/ui";
// ```
import androidx.compose.ui.Alignment
// What:     `import androidx.compose.ui.Modifier` applies the row's padding, size and test tag.
// Why:      The line and its link use modifiers for layout and test lookup.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from "compose/ui";
// ```
import androidx.compose.ui.Modifier
// What:     `import androidx.compose.ui.platform.testTag` names the Settings line and link for wiring tests.
// Why:      Tests find the line and its action by tag rather than by position or wording.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from "compose/ui/platform";
// ```
import androidx.compose.ui.platform.testTag
// What:     `import androidx.compose.ui.unit.Dp` and `dp` type the row's density-independent sizes.
// Why:      The action target and edge inset are dp measurements.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
// What:     `import dev.monochromatic.musicplayer.core.ReadOnlyFolderNotice` supplies the notice's title and address.
// Why:      The Settings line shows the decided notice and never decides which text belongs to a situation.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ReadOnlyFolderNotice } from "./core/ReadOnlyFolderNotice";
// ```
import dev.monochromatic.musicplayer.core.ReadOnlyFolderNotice
// What:     `import dev.monochromatic.musicplayer.core.SETTINGS_GROUP_RADIUS_DP` is the shared Settings corner radius.
// Why:      The line borrows the radius of the Settings rows around it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SETTINGS_GROUP_RADIUS_DP } from "./core/SettingsLayout";
// ```
import dev.monochromatic.musicplayer.core.SETTINGS_GROUP_RADIUS_DP

// What:     `internal val READ_ONLY_FOLDER_NOTICE_EDGE_INSET: Dp = 16.dp` is the inset of the Settings line.
// Why:      The line keeps the Settings page's 16 dp horizontal margin, which the in-window notice also used before it
//           was taken out.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_NOTICE_EDGE_INSET = 16;
// ```
/** Distance between the Settings line and the page's start and end edges, in dp. */
internal val READ_ONLY_FOLDER_NOTICE_EDGE_INSET: Dp = 16.dp

// What:     `internal val READ_ONLY_FOLDER_NOTICE_ACTION_TARGET: Dp = 48.dp` is the smallest size of the link.
// Why:      The accessibility floor requires every action, including the Settings Learn more link, to be at least
//           48 dp by 48 dp.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_NOTICE_ACTION_TARGET = 48;
// ```
/** Minimum width and height of the Settings line's Learn more action. */
internal val READ_ONLY_FOLDER_NOTICE_ACTION_TARGET: Dp = 48.dp

// What:     `internal const val SETTINGS_READ_ONLY_FOLDER_NOTICE_TAG` names the Settings line for wiring tests.
// Why:      The wiring test finds the line by tag rather than by its text.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_READ_ONLY_FOLDER_NOTICE_TAG = "settings-read-only-folder-notice";
// ```
/** Test tag of the Settings line that states a read-only folder. */
internal const val SETTINGS_READ_ONLY_FOLDER_NOTICE_TAG: String = "settings-read-only-folder-notice"

// What:     `internal const val SETTINGS_READ_ONLY_FOLDER_NOTICE_LINK_TAG` names the Settings line's link.
// Why:      The wiring test measures the link's target and presses it.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_READ_ONLY_FOLDER_NOTICE_LINK_TAG = "settings-read-only-folder-notice-link";
// ```
/** Test tag of the Settings line's Learn more action. */
internal const val SETTINGS_READ_ONLY_FOLDER_NOTICE_LINK_TAG: String = "settings-read-only-folder-notice-link"

// What:     `@Composable internal fun settingsReadOnlyFolderNoticeRow(notice, onLearnMore, textBounds)` draws the
//           Settings line that states a read-only folder while it is true.
// Why:      D147 keeps the line in Settings with the same title and link for as long as the folder cannot be written,
//           without a warning sign, because it is the only sign when notifications are switched off.
//
// In TS you'd write (pseudocode):
// ```ts
// function SettingsReadOnlyFolderNoticeRow({ notice, onLearnMore, textBounds }: {
//   notice: ReadOnlyFolderNotice; onLearnMore(url: string): void; textBounds?: Modifier;
// }): UIElement
// ```
/**
 * Draws the Settings line for an open read-only folder: its bold first line and the same Learn more link, with no
 * warning sign.
 *
 * @param notice the decided notice whose title and help address the line shows
 * @param onLearnMore receives the help page's address when Learn more is pressed
 * @param textBounds modifier that reports the row's text to the Settings form for the hinge band
 */
@Composable
internal fun settingsReadOnlyFolderNoticeRow(
    notice: ReadOnlyFolderNotice,
    onLearnMore: (String) -> Unit,
    textBounds: Modifier = Modifier,
) {
    // What:     `val shape` is the Settings group's rounded row shape.
    // Why:      The line stands among Settings rows and borrows their corner radius.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shape = { borderRadius: SETTINGS_GROUP_RADIUS_DP };
    // ```
    /** Rounded corner shape of the Settings line. */
    val shape: RoundedCornerShape = RoundedCornerShape(SETTINGS_GROUP_RADIUS_DP.dp)
    // What:     `Row(...)` draws the title and the Learn more action on the neutral surface fill.
    // Why:      The row states the situation without a warning sign or warning colour, and stays quieter than the
    //           settings around it. Its Learn more action keeps the 48 dp by 48 dp target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // <div style={{ display: "flex", alignItems: "center", background: scheme.surfaceContainerHigh,
    //   borderRadius: 16, padding: [12, 16] }}>
    //   <span style={{ flex: 1 }}>{notice.title}</span>
    //   <button style={{ minWidth: 48, minHeight: 48 }}
    //     onClick={() => onLearnMore(notice.helpPageUrl)}>Learn more</button>
    // </div>
    // ```
    Row(
        modifier = Modifier
            .padding(horizontal = READ_ONLY_FOLDER_NOTICE_EDGE_INSET)
            .defaultMinSize(minHeight = READ_ONLY_FOLDER_NOTICE_ACTION_TARGET)
            .testTag(SETTINGS_READ_ONLY_FOLDER_NOTICE_TAG)
            .background(color = MaterialTheme.colorScheme.surfaceContainerHigh, shape = shape)
            .padding(
                start = READ_ONLY_FOLDER_NOTICE_EDGE_INSET,
                end = 8.dp,
                top = 8.dp,
                bottom = 8.dp,
            ),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        // What:     The Settings line's text is the notice's bold first line.
        // Why:      The design says Settings states the situation in one line, which is the first line that says what
        //           is the case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // <span style={{ flex: 1 }}>{notice.title}</span>
        // ```
        Text(
            text = notice.title,
            color = MaterialTheme.colorScheme.onSurface,
            style = MaterialTheme.typography.bodyMedium,
            modifier = Modifier.weight(1f).then(textBounds),
        )
        // What:     `Spacer(Modifier.width(8.dp))` separates the line's text from its action.
        // Why:      The two never touch even when the title wraps at a large text size.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // <div style={{ width: 8 }} />
        // ```
        Spacer(modifier = Modifier.width(8.dp))
        // What:     `TextButton(onClick = { onLearnMore(notice.helpPageUrl) })` draws the Learn more link.
        // Why:      D147 keeps the same link in Settings, and the action gives the address to the callback without
        //           opening anything here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // <button style={{ minWidth: 48, minHeight: 48 }} onClick={() => onLearnMore(notice.helpPageUrl)}>
        //   Learn more
        // </button>
        // ```
        TextButton(
            onClick = { onLearnMore(notice.helpPageUrl) },
            modifier = Modifier
                .defaultMinSize(
                    minWidth = READ_ONLY_FOLDER_NOTICE_ACTION_TARGET,
                    minHeight = READ_ONLY_FOLDER_NOTICE_ACTION_TARGET,
                )
                .testTag(SETTINGS_READ_ONLY_FOLDER_NOTICE_LINK_TAG),
        ) {
            // What:     The action's label is the design's words `Learn more`.
            // Why:      D147 asks Settings to show the same link the notification shows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Learn more
            // ```
            Text(text = "Learn more")
        }
    }
}
