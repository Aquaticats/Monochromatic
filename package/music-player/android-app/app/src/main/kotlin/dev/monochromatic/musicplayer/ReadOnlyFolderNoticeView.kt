// What:     `package dev.monochromatic.musicplayer` places the read-only folder notice's composable
//           and its Settings line beside the player's other notice surfaces.
// Why:      The notice is information about the opened folder, so it reuses the player's own
//           theme roles, corner radius, edge inset and 48 dp action targets.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Compose's layout imports supply the column, row, spacing and size modifiers the notice
//           and its Settings line are built from.
// Why:      The notice is a column of a bold line, a paragraph and an action row whose targets are
//           at least 48 dp by 48 dp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Column, Row, Spacer, defaultMinSize, padding, width, Arrangement } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape

// What:     Material 3's surface, text and text-button imports draw the notice with the player's
//           theme roles and stock controls.
// Why:      A `TextButton` already draws its keyboard focus, hover and press state, and the surface
//           applies the notice's shape, fill and border.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme, Surface, Text, TextButton, Surface? } from "material3";
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton

// What:     Compose runtime's `Composable` marks the functions that emit UI.
// Why:      Every drawing function in this file takes part in composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from "compose/runtime";
// ```
import androidx.compose.runtime.Composable

// What:     `Modifier` chains the notice's padding, tag and size, and `testTag` names its nodes for
//           tests.
// Why:      The wiring tests locate the notice, its title, its paragraph and its actions by tag
//           rather than by position or wording.
//
// In TS you'd write (pseudocode):
// ```ts
// import { type Modifier } from "compose/ui";
// import { testTag } from "compose/ui/platform";
// ```
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

// What:     The core notice type supplies the situation, the bold line, the paragraph, the change
//           flag and the help page's address.
// Why:      The view draws the decided notice and never decides which text belongs to a situation.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ReadOnlyFolderNotice } from "dev.monochromatic.musicplayer/core/ReadOnlyFolderNotice";
// ```
import dev.monochromatic.musicplayer.core.ReadOnlyFolderNotice
import dev.monochromatic.musicplayer.core.SETTINGS_GROUP_RADIUS_DP

// What:     `enum class ReadOnlyFolderNoticePlacement` names the two placements the owner compares.
// Why:      One enum lets the player screen and its tests name the placement that takes room from
//           the list and the one that floats over the list's end.
//
// In TS you'd write (pseudocode):
// ```ts
// type ReadOnlyFolderNoticePlacement = "TAKES_ROOM" | "OVER_LIST_END";
// ```
/** Where the player draws the read-only folder notice. */
enum class ReadOnlyFolderNoticePlacement {
    /** Under the top bar, taking its room from the list so the list moves down. */
    TAKES_ROOM,
    /** Floating over the end of the list, above the player's controls. */
    OVER_LIST_END,
}

// What:     `internal val READ_ONLY_FOLDER_NOTICE_CORNER_RADIUS: Dp = 24.dp` rounds the notice like
//           the player's feedback notices.
// Why:      The player's notices already use a 24 dp floating surface, so the new notice borrows
//           that accepted measure rather than inventing another.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_NOTICE_CORNER_RADIUS = 24;
// ```
/** Corner radius of the read-only folder notice surface, matching the player's feedback pill. */
internal val READ_ONLY_FOLDER_NOTICE_CORNER_RADIUS: Dp = 24.dp

// What:     `internal val READ_ONLY_FOLDER_NOTICE_EDGE_INSET: Dp = 16.dp` is the inset between the
//           notice and the window edges.
// Why:      The feedback overlay keeps the same 16 dp from the start and end edges, so both notice
//           surfaces line up on the same margin.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_NOTICE_EDGE_INSET = 16;
// ```
/** Distance between the notice and the window's start and end edges, matching the feedback overlay. */
internal val READ_ONLY_FOLDER_NOTICE_EDGE_INSET: Dp = 16.dp

// What:     `internal val READ_ONLY_FOLDER_NOTICE_PADDING: Dp = 16.dp` pads the surface around its
//           text and actions.
// Why:      It matches the feedback notice's start inset, so the notice's text starts at the same
//           distance from its surface edge.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_NOTICE_PADDING = 16;
// ```
/** Padding between the notice's surface edge and its text. */
internal val READ_ONLY_FOLDER_NOTICE_PADDING: Dp = 16.dp

// What:     `internal val READ_ONLY_FOLDER_NOTICE_PADDING_BELOW_ACTIONS: Dp = 8.dp` is the padding under the actions.
// Why:      A 48 dp action has empty room of its own above and below its word. With the full padding below it, the
//           notice looked empty at its end, so this one is smaller and the two ends look alike.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_NOTICE_PADDING_BELOW_ACTIONS = 8;
// ```
/** Padding between the notice's actions, which have empty room of their own, and its lower edge. */
internal val READ_ONLY_FOLDER_NOTICE_PADDING_BELOW_ACTIONS: Dp = 8.dp

// What:     `internal val READ_ONLY_FOLDER_NOTICE_ACTION_TARGET: Dp = 48.dp` is the smallest width
//           and height of OK and Learn more.
// Why:      The design's accessibility floor requires every action to be at least 48 dp by 48 dp,
//           and an explicit layout bound keeps adjacent targets from overlapping.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_NOTICE_ACTION_TARGET = 48;
// ```
/** Minimum width and height of the notice's OK and Learn more actions. */
internal val READ_ONLY_FOLDER_NOTICE_ACTION_TARGET: Dp = 48.dp

// What:     Test tags name the notice's nodes for the wiring cases.
// Why:      The cases measure the surface and its actions and read the text layout by tag, not by
//           wording alone.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_NOTICE_TAG = "read-only-folder-notice";
// ```
/** Test tag of the notice's surface. */
internal const val READ_ONLY_FOLDER_NOTICE_TAG: String = "read-only-folder-notice"

/** Test tag of the notice's bold first line. */
internal const val READ_ONLY_FOLDER_NOTICE_TITLE_TAG: String = "read-only-folder-notice-title"

/** Test tag of the notice's paragraph below the bold line. */
internal const val READ_ONLY_FOLDER_NOTICE_BODY_TAG: String = "read-only-folder-notice-body"

/** Test tag of the notice's OK action. */
internal const val READ_ONLY_FOLDER_NOTICE_OK_TAG: String = "read-only-folder-notice-ok"

/** Test tag of the notice's Learn more action. */
internal const val READ_ONLY_FOLDER_NOTICE_LEARN_MORE_TAG: String = "read-only-folder-notice-learn-more"

/** Test tag of the Settings line that states a read-only folder. */
internal const val SETTINGS_READ_ONLY_FOLDER_NOTICE_TAG: String = "settings-read-only-folder-notice"

/** Test tag of the Settings line's Learn more action. */
internal const val SETTINGS_READ_ONLY_FOLDER_NOTICE_LINK_TAG: String = "settings-read-only-folder-notice-link"

// What:     `internal data class ReadOnlyFolderNoticeStyle` holds the border width and elevation of
//           one notice kind.
// Why:      The three change notices stand out by more than colour alone, and a plain value lets a
//           JVM test compare the boundary and elevation of a change with an ordinary notice.
//
// In TS you'd write (pseudocode):
// ```ts
// type ReadOnlyFolderNoticeStyle = { borderWidthDp: number; elevationDp: number };
// ```
/** Border width and elevation that make a notice's kind visible beyond its colour. */
internal data class ReadOnlyFolderNoticeStyle(
    /** Width of the border drawn around the surface, in dp. */
    val borderWidthDp: Float,
    /** Shadow elevation under the surface, in dp. */
    val elevationDp: Float,
)

// What:     `internal fun readOnlyFolderNoticeStyle(isChange: Boolean): ReadOnlyFolderNoticeStyle`
//           gives an ordinary notice a thin border and no shadow, and a change notice a thicker
//           border and a shadow.
// Why:      The design allows the three change texts to stand out a little more by more than colour
//           alone, so boundary weight and elevation carry the difference.
//
// In TS you'd write (pseudocode):
// ```ts
// function readOnlyFolderNoticeStyle(isChange: boolean): ReadOnlyFolderNoticeStyle {
//   return isChange ? { borderWidthDp: 2, elevationDp: 2 } : { borderWidthDp: 1, elevationDp: 0 };
// }
// ```
/**
 * Returns the border width and elevation of a read-only folder notice.
 *
 * @param isChange whether the notice reports one of the three changes
 * @return a thicker border and a small shadow for a change, a thin border and none otherwise
 */
internal fun readOnlyFolderNoticeStyle(isChange: Boolean): ReadOnlyFolderNoticeStyle {
    if (isChange) {
        return ReadOnlyFolderNoticeStyle(borderWidthDp = 2f, elevationDp = 2f)
    }
    return ReadOnlyFolderNoticeStyle(borderWidthDp = 1f, elevationDp = 0f)
}

// What:     `@Composable fun readOnlyFolderNotice(notice, onDismiss, onLearnMore, modifier)` draws
//           one notice: its bold first line, the paragraph below it, then OK and Learn more.
// Why:      The design fixes that shape for every situation, keeps the notice as information
//           rather than a fault, and hands Learn more's address to a callback that opens nothing
//           here.
//
// In TS you'd write (pseudocode):
// ```ts
// function ReadOnlyFolderNotice(
//   { notice, onDismiss, onLearnMore, modifier }: {
//     notice: ReadOnlyFolderNotice; onDismiss(): void; onLearnMore(url: string): void; modifier?: Modifier;
//   },
// ): UIElement
// ```
/**
 * Draws the read-only folder notice as a rounded surface with a bold line, a paragraph and two actions.
 *
 * The notice is information, so it carries no warning sign and no warning colour; OK calls [onDismiss] and Learn
 * more hands [ReadOnlyFolderNotice.helpPageUrl] to [onLearnMore], which opens nothing in a preview or test.
 * Neither action takes keyboard focus when the notice appears.
 *
 * @param notice the decided wording, change flag and help address to draw
 * @param onDismiss called when OK is pressed, which closes the notice
 * @param onLearnMore receives the help page's address when Learn more is pressed
 * @param modifier modifier applied to the notice's surface
 */
@Composable
fun readOnlyFolderNotice(
    notice: ReadOnlyFolderNotice,
    onDismiss: () -> Unit,
    onLearnMore: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    // What:     `val style` is the notice's border width and elevation, which differ for a change.
    // Why:      One call holds the rule that a change stands out by more than colour alone, so the
    //           drawing here and a test ask the same place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const style = readOnlyFolderNoticeStyle(notice.isChange);
    // ```
    /** Border width and elevation of this notice's kind. */
    val style: ReadOnlyFolderNoticeStyle = readOnlyFolderNoticeStyle(notice.isChange)
    // What:     `val shape` is the rounded corner shape of the notice surface.
    // Why:      The corners match the player's feedback notice radius, so the new notice looks like
    //           part of the same player.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shape = { borderRadius: 24 };
    // ```
    /** Rounded corner shape of the notice surface. */
    val shape: RoundedCornerShape = RoundedCornerShape(READ_ONLY_FOLDER_NOTICE_CORNER_RADIUS)
    // What:     `Surface(...)` draws the notice with the theme's menu surface, an outline border and
    //           the change's elevation.
    // Why:      A surface provides the container colour and its border without any warning colour,
    //           and it announces the notice politely without claiming keyboard focus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // <div role="status" aria-live="polite" style={{
    //   background: scheme.surfaceContainerHigh, border: `${style.borderWidthDp}px solid ...`,
    //   borderRadius: 24, padding: 16 }}>
    //   ...
    // </div>
    // ```
    Surface(
        modifier = modifier
            .testTag(READ_ONLY_FOLDER_NOTICE_TAG)
            .semantics { liveRegion = LiveRegionMode.Polite },
        shape = shape,
        color = MaterialTheme.colorScheme.surfaceContainerHigh,
        contentColor = MaterialTheme.colorScheme.onSurface,
        tonalElevation = 0.dp,
        shadowElevation = style.elevationDp.dp,
        border = BorderStroke(
            width = style.borderWidthDp.dp,
            color = if (notice.isChange) {
                MaterialTheme.colorScheme.outline
            } else {
                MaterialTheme.colorScheme.outlineVariant
            },
        ),
    ) {
        // What:     `Column(...)` stacks the bold line, the paragraph and the action row.
        // Why:      The design's order is one bold line that says what is the case, one paragraph
        //           below, and two actions at the end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // <div style={{ display: "flex", flexDirection: "column", padding: "16px 16px 8px" }}>
        //   <strong>{notice.title}</strong>
        //   <p>{notice.body}</p>
        //   <div style={{ display: "flex", justifyContent: "flex-end" }}>...</div>
        // </div>
        // ```
        Column(
            modifier = Modifier.padding(
                start = READ_ONLY_FOLDER_NOTICE_PADDING,
                end = READ_ONLY_FOLDER_NOTICE_PADDING,
                top = READ_ONLY_FOLDER_NOTICE_PADDING,
                bottom = READ_ONLY_FOLDER_NOTICE_PADDING_BELOW_ACTIONS,
            ),
        ) {
            // What:     `Text(notice.title, ...)` draws the bold first line with no line cap.
            // Why:      The design's first words must be readable whole at every window and text
            //           size, so the line wraps instead of ending in an ellipsis.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // <span style={{ fontWeight: "bold", fontSize: 16 }}>{notice.title}</span>
            // ```
            Text(
                text = notice.title,
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.Bold,
                modifier = Modifier.testTag(READ_ONLY_FOLDER_NOTICE_TITLE_TAG),
            )
            // What:     `Spacer(Modifier.height(8.dp))` separates the bold line from its paragraph.
            // Why:      The design puts the paragraph below the bold line with a small gap.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // <div style={{ height: 8 }} />
            // ```
            Spacer(modifier = Modifier.height(8.dp))
            // What:     `Text(notice.body, ...)` draws the paragraph with no line cap and no ellipsis.
            // Why:      The whole text must be readable at every window and text size without being
            //           cut, so the paragraph wraps to as many lines as it needs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // <p style={{ fontSize: 14 }}>{notice.body}</p>
            // ```
            Text(
                text = notice.body,
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurface,
                modifier = Modifier.testTag(READ_ONLY_FOLDER_NOTICE_BODY_TAG),
            )
            // What:     `Spacer(Modifier.height(8.dp))` separates the paragraph from the action row.
            // Why:      The actions sit below the text without crowding it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // <div style={{ height: 8 }} />
            // ```
            Spacer(modifier = Modifier.height(8.dp))
            // What:     `Row(...)` places OK and Learn more at the end of the notice.
            // Why:      The two actions sit side by side as the design lists them, with OK first.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // <div style={{ display: "flex", justifyContent: "flex-end", gap: 8 }}>
            //   <button style={{ minWidth: 48, minHeight: 48 }} onClick={onDismiss}>OK</button>
            //   <button style={{ minWidth: 48, minHeight: 48 }} onClick={() => onLearnMore(notice.helpPageUrl)}>
            //     Learn more
            //   </button>
            // </div>
            // ```
            Row(
                modifier = Modifier.align(Alignment.End),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                // What:     `TextButton(onClick = onDismiss)` draws OK, the action that closes the notice.
                // Why:      The design names OK as the action that closes the notice, and the button
                //           keeps at least a 48 dp by 48 dp target.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // <button onClick={onDismiss} style={{ minWidth: 48, minHeight: 48 }}>OK</button>
                // ```
                TextButton(
                    onClick = onDismiss,
                    modifier = Modifier
                        .defaultMinSize(
                            minWidth = READ_ONLY_FOLDER_NOTICE_ACTION_TARGET,
                            minHeight = READ_ONLY_FOLDER_NOTICE_ACTION_TARGET,
                        )
                        .testTag(READ_ONLY_FOLDER_NOTICE_OK_TAG),
                ) {
                    // What:     The button's label is the design's word `OK`.
                    // Why:      The design names the closing action OK.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // OK
                    // ```
                    Text(text = "OK")
                }
                // What:     `TextButton(onClick = { onLearnMore(notice.helpPageUrl) })` draws Learn more,
                //           which gives the address to the callback and opens nothing itself.
                // Why:      The design says Learn more gives the address of the help page to a callback,
                //           and that it opens nothing itself in a preview or test.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // <button onClick={() => onLearnMore(notice.helpPageUrl)} style={{ minWidth: 48, minHeight: 48 }}>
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
                        .testTag(READ_ONLY_FOLDER_NOTICE_LEARN_MORE_TAG),
                ) {
                    // What:     The button's label is the design's words `Learn more`.
                    // Why:      The design names the second action Learn more.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // Learn more
                    // ```
                    Text(text = "Learn more")
                }
            }
        }
    }
}

// What:     `@Composable internal fun settingsReadOnlyFolderNoticeRow(notice, onLearnMore, textBounds)`
//           draws the Settings line that states a read-only folder while it is true.
// Why:      The design asks Settings to state it in one line with the same link and without a warning
//           sign, so this row shows the title and a Learn more action and reuses the theme's tonal row.
//
// In TS you'd write (pseudocode):
// ```ts
// function SettingsReadOnlyFolderNoticeRow({ notice, onLearnMore }: {
//   notice: ReadOnlyFolderNotice; onLearnMore(url: string): void;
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
    // What:     `Row(...)` draws the title and the Learn more action on the notice's own neutral fill.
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
        // Why:      The design says Settings states the situation in one line, which is the first
        //           line that says what is the case.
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
        // What:     `TextButton(onClick = { onLearnMore(notice.helpPageUrl) })` draws the same Learn
        //           more link the player notice has.
        // Why:      The design asks Settings to carry the same link, and the action gives the address
        //           to the callback without opening anything here.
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
            // Why:      The design asks Settings to show the same link the notice shows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Learn more
            // ```
            Text(text = "Learn more")
        }
    }
}
